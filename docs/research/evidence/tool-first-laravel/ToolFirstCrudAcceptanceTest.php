<?php

declare(strict_types=1);

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Database\QueryException;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;
use Tests\TestCase;

/**
 * Independent behavior oracle for two frozen tool-first specs.
 * In a disposable starter app only. No use of generated test plan or model.
 */
final class ToolFirstCrudAcceptanceTest extends TestCase
{
    use RefreshDatabase;

    private const INVENTORY = '/tinybuilder/inventory-items';
    private const READING = '/tinybuilder/reading-entries';

    public function test_anonymous_json_requests_cannot_use_either_resource(): void
    {
        foreach ([self::INVENTORY, self::READING] as $base) {
            $this->getJson($base)->assertUnauthorized();
            $this->postJson($base, [])->assertUnauthorized();
            $this->getJson($base.'/1')->assertUnauthorized();
            $this->patchJson($base.'/1', [])->assertUnauthorized();
            $this->deleteJson($base.'/1')->assertUnauthorized();
        }
        $this->assertDatabaseCount('tb_inventory_items', 0);
        $this->assertDatabaseCount('tb_reading_entries', 0);
    }

    public function test_inventory_full_lifecycle_validation_and_tenant_boundary(): void
    {
        $alice = User::factory()->create();
        $bob = User::factory()->create();
        $this->actingAs($alice, 'web');
        $created = $this->postJson(self::INVENTORY, [
            'label' => 'Cable', 'quantity' => 0, 'is_active' => false,
            'user_id' => $bob->id, 'extra' => 'ignore-me',
        ])->assertCreated()
            ->assertJsonPath('label', 'Cable')
            ->assertJsonPath('quantity', 0)
            ->assertJsonPath('is_active', false)
            ->assertJsonPath('notes', null)
            ->assertJsonMissingPath('user_id')
            ->assertJsonMissingPath('extra');
        $id = $created->json('id');
        $this->assertDatabaseHas('tb_inventory_items', ['id' => $id, 'user_id' => $alice->id]);

        $this->postJson(self::INVENTORY, ['label' => str_repeat('a', 33), 'quantity' => 2147483648, 'is_active' => 'no', 'notes' => str_repeat('a', 101)])
            ->assertUnprocessable()->assertJsonValidationErrors(['label', 'quantity', 'is_active', 'notes']);
        $this->postJson(self::INVENTORY, [])->assertUnprocessable()->assertJsonValidationErrors(['label', 'quantity', 'is_active']);
        $this->assertDatabaseCount('tb_inventory_items', 1);
        $this->getJson(self::INVENTORY.'/'.$id)->assertOk()->assertJsonPath('label', 'Cable')->assertJsonPath('quantity', 0);

        $this->patchJson(self::INVENTORY.'/'.$id, ['label' => null])->assertUnprocessable()->assertJsonValidationErrors('label');
        $this->patchJson(self::INVENTORY.'/'.$id, ['quantity' => 4, 'notes' => 'restocked', 'user_id' => $bob->id])
            ->assertOk()->assertJsonPath('quantity', 4)->assertJsonPath('label', 'Cable')->assertJsonPath('is_active', false)->assertJsonPath('notes', 'restocked');
        $this->patchJson(self::INVENTORY.'/'.$id, ['notes' => null])->assertOk()->assertJsonPath('notes', null);
        $this->assertDatabaseHas('tb_inventory_items', ['id' => $id, 'user_id' => $alice->id, 'quantity' => 4, 'notes' => null]);

        $this->actingAs($bob, 'web');
        $this->getJson(self::INVENTORY)->assertOk()->assertJsonCount(0, 'data')->assertJsonPath('total', 0);
        $this->getJson(self::INVENTORY.'/'.$id)->assertNotFound();
        $this->patchJson(self::INVENTORY.'/'.$id, ['quantity' => 100])->assertNotFound();
        $this->deleteJson(self::INVENTORY.'/'.$id)->assertNotFound();
        $foreign = $this->postJson(self::INVENTORY, ['label' => 'Bob only', 'quantity' => 7, 'is_active' => true])->assertCreated()->json('id');

        $this->actingAs($alice, 'web');
        $this->getJson(self::INVENTORY)->assertOk()->assertJsonCount(1, 'data')->assertJsonPath('data.0.id', $id);
        $this->getJson(self::INVENTORY.'/abc')->assertNotFound();
        $this->deleteJson(self::INVENTORY.'/'.$id)->assertNoContent();
        $this->getJson(self::INVENTORY.'/'.$id)->assertNotFound();
        $this->assertDatabaseMissing('tb_inventory_items', ['id' => $id]);
        $this->assertDatabaseHas('tb_inventory_items', ['id' => $foreign, 'user_id' => $bob->id]);
    }

    public function test_inventory_pagination_is_stable_and_owner_only(): void
    {
        $alice = User::factory()->create();
        $bob = User::factory()->create();
        $ids = [];
        foreach (range(1, 21) as $n) {
            $ids[] = DB::table('tb_inventory_items')->insertGetId(['user_id' => $alice->id, 'label' => 'item-'.$n, 'quantity' => $n, 'is_active' => true]);
        }
        DB::table('tb_inventory_items')->insert(['user_id' => $bob->id, 'label' => 'other', 'quantity' => 1, 'is_active' => true]);
        $this->actingAs($alice, 'web')
            ->getJson(self::INVENTORY.'?per_page=999')
            ->assertOk()->assertJsonPath('total', 21)->assertJsonPath('per_page', 20)
            ->assertJsonCount(20, 'data')->assertJsonPath('data.0.id', $ids[0])->assertJsonPath('data.19.id', $ids[19])
            ->assertJsonMissingPath('data.0.user_id');
        $this->getJson(self::INVENTORY.'?page=2')->assertOk()->assertJsonCount(1, 'data')->assertJsonPath('data.0.id', $ids[20]);
    }

    public function test_reading_full_lifecycle_and_nullable_numeric_boolean_fields(): void
    {
        $alice = User::factory()->create();
        $bob = User::factory()->create();
        $this->actingAs($alice, 'web');
        $created = $this->postJson(self::READING, ['title' => 'Book', 'remarks' => 'Read later', 'user_id' => $bob->id])
            ->assertCreated()->assertJsonPath('title', 'Book')->assertJsonPath('summary', null)->assertJsonPath('pages', null)->assertJsonPath('finished', null)->assertJsonMissingPath('user_id');
        $id = $created->json('id');
        $this->assertDatabaseHas('tb_reading_entries', ['id' => $id, 'user_id' => $alice->id]);
        $this->postJson(self::READING, ['title' => 'x', 'remarks' => str_repeat('a', 257), 'summary' => str_repeat('b', 25), 'pages' => 3.5, 'finished' => 'invalid'])
            ->assertUnprocessable()->assertJsonValidationErrors(['remarks', 'summary', 'pages', 'finished']);
        $this->assertDatabaseCount('tb_reading_entries', 1);
        $this->patchJson(self::READING.'/'.$id, ['summary' => 'short', 'pages' => 128, 'finished' => false])
            ->assertOk()->assertJsonPath('pages', 128)->assertJsonPath('finished', false)->assertJsonPath('summary', 'short')->assertJsonPath('remarks', 'Read later');
        $this->patchJson(self::READING.'/'.$id, ['pages' => null, 'finished' => null, 'user_id' => $bob->id])
            ->assertOk()->assertJsonPath('pages', null)->assertJsonPath('finished', null)->assertJsonPath('summary', 'short');
        $this->patchJson(self::READING.'/'.$id, ['title' => null])->assertUnprocessable()->assertJsonValidationErrors('title');
        $this->getJson(self::READING.'/'.$id)->assertOk()->assertJsonPath('title', 'Book')->assertJsonPath('summary', 'short');

        $this->actingAs($bob, 'web');
        $this->getJson(self::READING)->assertOk()->assertJsonCount(0, 'data');
        $this->getJson(self::READING.'/'.$id)->assertNotFound();
        $this->patchJson(self::READING.'/'.$id, ['title' => 'bad'])->assertNotFound();
        $this->deleteJson(self::READING.'/'.$id)->assertNotFound();
        $this->actingAs($alice, 'web')->getJson(self::READING)->assertOk()->assertJsonPath('data.0.id', $id);
        $this->getJson(self::READING.'/not-an-id')->assertNotFound();
        $this->deleteJson(self::READING.'/'.$id)->assertNoContent();
        $this->assertDatabaseMissing('tb_reading_entries', ['id' => $id]);
    }

    public function test_ownership_foreign_key_restricts_user_deletion(): void
    {
        $owner = User::factory()->create();
        $this->actingAs($owner, 'web')->postJson(self::INVENTORY, ['label' => 'retain', 'quantity' => 1, 'is_active' => true])->assertCreated();
        try {
            DB::table('users')->where('id', $owner->id)->delete();
            $this->fail('Owner deletion must be restricted while a resource exists.');
        } catch (QueryException $e) {
            $this->assertDatabaseHas('users', ['id' => $owner->id]);
            $this->assertDatabaseHas('tb_inventory_items', ['user_id' => $owner->id]);
        }
    }

    public function test_generated_migrations_roll_back_only_their_resource_tables(): void
    {
        $a = require database_path('migrations/2026_12_23_180001_create_tb_inventory_items_table.php');
        $b = require database_path('migrations/2026_12_23_180002_create_tb_reading_entries_table.php');
        $this->assertTrue(Schema::hasTable('tb_inventory_items'));
        $this->assertTrue(Schema::hasTable('tb_reading_entries'));
        $b->down();
        $a->down();
        $this->assertFalse(Schema::hasTable('tb_inventory_items'));
        $this->assertFalse(Schema::hasTable('tb_reading_entries'));
        $this->assertTrue(Schema::hasTable('users'));
        $a->up();
        $b->up();
        $this->assertTrue(Schema::hasTable('tb_inventory_items'));
        $this->assertTrue(Schema::hasTable('tb_reading_entries'));
    }
}
