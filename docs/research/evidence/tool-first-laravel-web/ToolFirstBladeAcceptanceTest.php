<?php

declare(strict_types=1);

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\DB;
use Tests\TestCase;

/** Independent server-rendered acceptance test; does not consume generated test plans. */
final class ToolFirstBladeAcceptanceTest extends TestCase
{
    use RefreshDatabase;

    private const BASE = '/tinybuilder/project-tasks';
    private const MANAGE = '/tinybuilder/project-tasks/manage';

    public function test_management_screen_requires_existing_web_authentication(): void
    {
        $this->get(self::MANAGE)->assertRedirect('/login');
        $this->getJson(self::MANAGE)->assertUnauthorized();
        $user = User::factory()->create();
        $this->actingAs($user, 'web')->get(self::MANAGE)
            ->assertOk()
            ->assertSee('No records yet.')
            ->assertSee('name="_token"', false)
            ->assertSee('name="title"', false)
            ->assertSee('name="completed"', false)
            ->assertSee('name="reviewed"', false)
            ->assertDontSee('<script', false);
    }

    public function test_real_html_forms_validation_escaping_owner_boundary_and_json_compatibility(): void
    {
        $alice = User::factory()->create();
        $bob = User::factory()->create();
        $this->actingAs($alice, 'web');

        $this->from(self::MANAGE)->post(self::BASE, ['title' => 'Retain title', 'completed' => 'invalid'])
            ->assertRedirect(self::MANAGE)->assertSessionHasErrors('completed');
        // Laravel 13.49's in-process session assertion restarts the store,
        // emptying the serialized ViewErrorBag on the next request. Native
        // route diagnostics reproduce this; follow a real redirect separately.
        $this->followingRedirects()->from(self::MANAGE)->post(self::BASE, ['title' => 'Retain title', 'completed' => 'invalid'])
            ->assertOk()->assertSee('Please correct the errors')->assertSee('value="Retain title"', false);

        $markup = '<script>alert(1)</script>';
        $this->from(self::MANAGE)->post(self::BASE, [
            'title' => $markup, 'details' => '<b>Memo</b>', 'effort' => '-2',
            'completed' => '0', 'reviewed' => '', 'user_id' => $bob->id,
        ])->assertRedirect(self::MANAGE)->assertSessionHas('status', 'Record created.');
        $row = DB::table('tb_project_tasks')->where('title', $markup)->first();
        $this->assertNotNull($row);
        $id = $row->id;
        $this->assertSame($alice->id, $row->user_id);
        $this->assertDatabaseHas('tb_project_tasks', ['id' => $id, 'effort' => -2, 'completed' => 0, 'reviewed' => null]);

        $this->get(self::MANAGE)->assertOk()
            ->assertSee('Record created.')
            ->assertSee($markup)
            ->assertSee('<b>Memo</b>')
            ->assertDontSee($markup, false)
            ->assertDontSee('<b>Memo</b>', false)
            ->assertSee('name="_token"', false)
            ->assertSee('name="_method" value="PATCH"', false)
            ->assertSee('name="_method" value="DELETE"', false);

        $this->from(self::MANAGE)->post(self::BASE.'/'.$id, [
            '_method' => 'PATCH', 'title' => 'Alice private revised', 'details' => '',
            'effort' => '', 'completed' => '1', 'reviewed' => '0', 'user_id' => $bob->id,
        ])->assertRedirect(self::MANAGE)->assertSessionHas('status', 'Record updated.');
        $this->assertDatabaseHas('tb_project_tasks', [
            'id' => $id, 'user_id' => $alice->id, 'title' => 'Alice private revised',
            'details' => null, 'effort' => null, 'completed' => 1, 'reviewed' => 0,
        ]);
        $this->getJson(self::BASE.'/'.$id)->assertOk()->assertJsonPath('completed', true)
            ->assertJsonPath('reviewed', false)->assertJsonPath('effort', null)->assertJsonMissingPath('user_id');

        $this->actingAs($bob, 'web');
        $other = $this->postJson(self::BASE, ['title' => 'Bob private', 'completed' => false])->assertCreated()->json('id');
        $this->get(self::MANAGE)->assertOk()->assertSee('Bob private')->assertDontSee('Alice private revised');
        $this->from(self::MANAGE)->post(self::BASE.'/'.$id, ['_method' => 'PATCH', 'title' => 'Intrusion'])->assertNotFound();
        $this->from(self::MANAGE)->post(self::BASE.'/'.$id, ['_method' => 'DELETE'])->assertNotFound();

        $this->actingAs($alice, 'web')->get(self::MANAGE)->assertOk()->assertSee('Alice private revised')->assertDontSee('Bob private');
        $this->getJson(self::BASE)->assertOk()->assertJsonCount(1, 'data')->assertJsonPath('data.0.id', $id);
        $this->post(self::BASE.'/'.$id, ['_method' => 'DELETE'])->assertRedirect(self::MANAGE)->assertSessionHas('status', 'Record deleted.');
        $this->assertDatabaseMissing('tb_project_tasks', ['id' => $id]);
        $this->assertDatabaseHas('tb_project_tasks', ['id' => $other, 'user_id' => $bob->id]);
        $this->getJson(self::BASE.'/'.$id)->assertNotFound();
    }

    public function test_management_pagination_uses_the_same_owner_scope(): void
    {
        $alice = User::factory()->create();
        $bob = User::factory()->create();
        foreach (range(1, 21) as $n) {
            DB::table('tb_project_tasks')->insert(['user_id' => $alice->id, 'title' => sprintf('Task-%02d', $n), 'completed' => false]);
        }
        DB::table('tb_project_tasks')->insert(['user_id' => $bob->id, 'title' => 'Foreign pagination entry', 'completed' => false]);
        $this->actingAs($alice, 'web')->get(self::MANAGE.'?per_page=999')->assertOk()
            ->assertSee('Task-01')->assertSee('Task-20')->assertDontSee('Task-21')
            ->assertSee('Page 1 of 2')->assertSee('Next')->assertDontSee('Foreign pagination entry');
        $this->get(self::MANAGE.'?page=2')->assertOk()->assertSee('Task-21')->assertDontSee('Task-01')
            ->assertSee('Page 2 of 2')->assertSee('Previous');
    }
}
