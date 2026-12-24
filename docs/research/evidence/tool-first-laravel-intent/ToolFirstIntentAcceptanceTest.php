<?php

declare(strict_types=1);

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\DB;
use Tests\TestCase;

/** Tests the separately generated, frozen human-oracle chore resource. */
final class ToolFirstIntentAcceptanceTest extends TestCase
{
    use RefreshDatabase;

    private const BASE = '/tinybuilder/chore-items';
    private const MANAGE = '/tinybuilder/chore-items/manage';

    public function test_guest_and_validation_contract(): void
    {
        $this->get(self::MANAGE)->assertRedirect('/login');
        $this->getJson(self::BASE)->assertUnauthorized();
        $this->postJson(self::BASE, ['title' => 'Unowned'])->assertUnauthorized();
        $alice = User::factory()->create();
        $this->actingAs($alice, 'web');
        $this->postJson(self::BASE, [])->assertUnprocessable()->assertJsonValidationErrors(['title', 'priority', 'completed']);
        $this->postJson(self::BASE, [
            'title' => str_repeat('a', 71), 'notes' => str_repeat('z', 251),
            'priority' => 'not integer', 'completed' => 'not boolean',
        ])->assertUnprocessable()->assertJsonValidationErrors(['title', 'notes', 'priority', 'completed']);
        $this->assertDatabaseCount('chore_items', 0);
        $this->followingRedirects()->from(self::MANAGE)->post(self::BASE, [
            'title' => 'Retain chore', 'priority' => 'wrong', 'completed' => '0',
        ])->assertOk()->assertSee('Please correct the errors')->assertSee('value="Retain chore"', false);
    }

    public function test_api_create_read_patch_delete_and_isolate_owners(): void
    {
        $alice = User::factory()->create();
        $bob = User::factory()->create();
        $this->actingAs($alice, 'web');
        $id = $this->postJson(self::BASE, [
            'title' => str_repeat('x', 70), 'notes' => str_repeat('n', 250),
            'priority' => -3, 'completed' => false, 'user_id' => $bob->id,
        ])->assertCreated()->assertJsonPath('priority', -3)->assertJsonPath('completed', false)
            ->assertJsonMissingPath('user_id')->json('id');
        $this->assertDatabaseHas('chore_items', ['id' => $id, 'user_id' => $alice->id, 'priority' => -3]);
        $this->getJson(self::BASE.'/'.$id)->assertOk()->assertJsonPath('title', str_repeat('x', 70));
        $this->patchJson(self::BASE.'/'.$id, ['completed' => true, 'notes' => null, 'user_id' => $bob->id])
            ->assertOk()->assertJsonPath('completed', true)->assertJsonPath('notes', null)->assertJsonPath('priority', -3);
        $this->patchJson(self::BASE.'/'.$id, ['priority' => null])->assertUnprocessable()->assertJsonValidationErrors('priority');
        $this->assertDatabaseHas('chore_items', ['id' => $id, 'user_id' => $alice->id, 'priority' => -3, 'completed' => 1]);
        $this->actingAs($bob, 'web');
        $foreign = $this->postJson(self::BASE, ['title' => 'Bob private', 'priority' => 1, 'completed' => false])
            ->assertCreated()->assertJsonPath('notes', null)->json('id');
        $this->getJson(self::BASE.'/'.$id)->assertNotFound();
        $this->patchJson(self::BASE.'/'.$id, ['title' => 'Forged'])->assertNotFound();
        $this->deleteJson(self::BASE.'/'.$id)->assertNotFound();
        $this->getJson(self::BASE)->assertOk()->assertJsonCount(1, 'data')->assertJsonPath('data.0.id', $foreign);
        $this->actingAs($alice, 'web')->deleteJson(self::BASE.'/'.$id)->assertNoContent();
        $this->assertDatabaseMissing('chore_items', ['id' => $id]);
        $this->assertDatabaseHas('chore_items', ['id' => $foreign, 'user_id' => $bob->id]);
    }

    public function test_blade_forms_and_escaping(): void
    {
        $alice = User::factory()->create();
        $bob = User::factory()->create();
        $this->actingAs($alice, 'web')->get(self::MANAGE)->assertOk()
            ->assertSee('No records yet.')->assertSee('name="_token"', false)
            ->assertSee('name="title"', false)->assertSee('name="notes"', false)
            ->assertSee('name="priority"', false)->assertSee('name="completed"', false);
        $title = '<script>alert(1)</script>';
        $this->from(self::MANAGE)->post(self::BASE, [
            'title' => $title, 'notes' => '<b>note</b>', 'priority' => '4', 'completed' => '0', 'user_id' => $bob->id,
        ])->assertRedirect(self::MANAGE)->assertSessionHas('status', 'Record created.');
        $row = DB::table('chore_items')->where('title', $title)->first();
        $this->assertNotNull($row);
        $this->assertSame($alice->id, $row->user_id);
        $this->get(self::MANAGE)->assertOk()->assertSee($title)->assertDontSee($title, false)
            ->assertSee('<b>note</b>')->assertDontSee('<b>note</b>', false)
            ->assertSee('name="_method" value="PATCH"', false)
            ->assertSee('name="_method" value="DELETE"', false);
        $this->from(self::MANAGE)->post(self::BASE.'/'.$row->id, [
            '_method' => 'PATCH', 'title' => 'Chore updated', 'notes' => '', 'priority' => '9', 'completed' => '1',
        ])->assertRedirect(self::MANAGE)->assertSessionHas('status', 'Record updated.');
        $this->assertDatabaseHas('chore_items', ['id' => $row->id, 'title' => 'Chore updated', 'notes' => null, 'priority' => 9, 'completed' => 1]);
        $this->actingAs($bob, 'web')->get(self::MANAGE)->assertOk()->assertDontSee('Chore updated');
        $this->post(self::BASE.'/'.$row->id, ['_method' => 'DELETE'])->assertNotFound();
        $this->actingAs($alice, 'web')->post(self::BASE.'/'.$row->id, ['_method' => 'DELETE'])
            ->assertRedirect(self::MANAGE)->assertSessionHas('status', 'Record deleted.');
        $this->assertDatabaseMissing('chore_items', ['id' => $row->id]);
    }

    public function test_owner_scoped_pagination(): void
    {
        $alice = User::factory()->create();
        $bob = User::factory()->create();
        foreach (range(1, 21) as $n) {
            DB::table('chore_items')->insert(['user_id' => $alice->id, 'title' => sprintf('Chore-%02d', $n), 'priority' => $n, 'completed' => false]);
        }
        DB::table('chore_items')->insert(['user_id' => $bob->id, 'title' => 'Foreign chore', 'priority' => 1, 'completed' => false]);
        $this->actingAs($alice, 'web')->get(self::MANAGE)->assertOk()->assertSee('Chore-01')->assertSee('Chore-20')
            ->assertDontSee('Chore-21')->assertDontSee('Foreign chore')->assertSee('Page 1 of 2');
        $this->get(self::MANAGE.'?page=2')->assertOk()->assertSee('Chore-21')
            ->assertDontSee('Chore-01')->assertDontSee('Foreign chore')->assertSee('Page 2 of 2');
    }
}
