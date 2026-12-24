<?php

declare(strict_types=1);

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\DB;
use Tests\TestCase;

/** Candidate v2 check for a disposable trusted ProjectTask fixture only. */
final class ToolFirstBladeEditTest extends TestCase
{
    use RefreshDatabase;

    private const BASE = '/tinybuilder/project-tasks';
    private const MANAGE = self::BASE.'/manage';

    public function test_failed_create_cannot_repopulate_an_edit_row(): void
    {
        $owner = User::factory()->create();
        $this->actingAs($owner, 'web');
        $id = DB::table('tb_project_tasks')->insertGetId([
            'user_id' => $owner->id, 'title' => 'Existing', 'completed' => true,
        ]);
        $this->followingRedirects()->from(self::MANAGE)->post(self::BASE, [
            '_tb_form' => 'project-tasks:'.$owner->id.':'.$id,
            'title' => '<b>New</b>', 'effort' => '2147483648', 'completed' => '0',
        ])->assertOk()->assertSee('Please correct the errors')
            ->assertSee('id="create-title" name="title" value="&lt;b&gt;New&lt;/b&gt;"', false)
            ->assertDontSee('<b>New</b>', false)
            ->assertSee('id="edit-'.$id.'-title" name="title" value="Existing"', false);
        $this->assertDatabaseCount('tb_project_tasks', 1);
        $this->assertDatabaseHas('tb_project_tasks', ['id' => $id, 'title' => 'Existing']);
    }

    public function test_failed_edit_restores_only_the_owned_row(): void
    {
        $alice = User::factory()->create();
        $bob = User::factory()->create();
        $this->actingAs($alice, 'web');
        $insert = static fn ($owner, $title) => DB::table('tb_project_tasks')->insertGetId([
            'user_id' => $owner->id, 'title' => $title, 'details' => 'Saved',
            'effort' => 7, 'completed' => true, 'reviewed' => true,
        ]);
        $id = $insert($alice, 'Original');
        $other = $insert($alice, 'Untouched');
        $foreign = $insert($bob, 'Private');
        $changes = [
            '_method' => 'PATCH', 'title' => '<b>Draft</b>', 'details' => '<em>Memo</em>',
            'effort' => '2147483648', 'completed' => '0', 'reviewed' => '',
            '_tb_form' => 'project-tasks:'.$alice->id.':create', 'user_id' => $bob->id,
        ];
        $this->from(self::MANAGE)->post(self::BASE.'/'.$foreign, $changes)->assertNotFound();
        // Follow the validation redirect directly, without restarting the test session.
        $page = $this->followingRedirects()->from(self::MANAGE)->post(self::BASE.'/'.$id, $changes);
        $page->assertOk()->assertSee('Please correct the errors')
            ->assertDontSee('Private')->assertDontSee('<b>Draft</b>', false)
            ->assertDontSee('<em>Memo</em>', false);
        $dom = new \DOMDocument();
        $this->assertTrue($dom->loadHTML($page->getContent(), LIBXML_NONET | LIBXML_NOERROR | LIBXML_NOWARNING));
        $xpath = new \DOMXPath($dom);
        $value = static fn ($path) => $xpath->evaluate("string($path)");
        foreach (['create' => '', 'edit-'.$id => '<b>Draft</b>', 'edit-'.$other => 'Untouched'] as $key => $title) {
            $this->assertSame(1, $xpath->query("//*[@id='$key-title']")->length);
            $this->assertSame($title, $value("//*[@id='$key-title']/@value"));
        }
        $this->assertSame('', $value("//*[@id='create-details']"));
        $this->assertSame('', $value("//*[@id='create-effort']/@value"));
        $this->assertSame('<em>Memo</em>', $value("//*[@id='edit-$id-details']"));
        $this->assertSame('2147483648', $value("//*[@id='edit-$id-effort']/@value"));
        $this->assertSame('0', $value("//*[@id='edit-$id-completed']/option[@selected]/@value"));
        $this->assertSame('1', $value("//*[@id='edit-$other-completed']/option[@selected]/@value"));
        $this->assertSame('Not specified', $value("//*[@id='edit-$id-reviewed']/option[@selected]"));
        $this->assertSame('Choose', $value("//*[@id='create-completed']/option[@selected]"));
        $this->assertDatabaseHas('tb_project_tasks', ['id' => $id, 'title' => 'Original', 'effort' => 7]);
        // A partial submission leaves omitted fields alone. Invalid arrays
        // must never be handed to Blade escaping as if they were text.
        $partial = $this->followingRedirects()->from(self::MANAGE)->post(self::BASE.'/'.$id, [
            '_method' => 'PATCH', 'details' => ['invalid'], 'effort' => '0',
        ]);
        $partial->assertOk()->assertSee('Please correct the errors')
            ->assertSee('id="edit-'.$id.'-title" name="title" value="Original"', false)
            ->assertSee('id="edit-'.$id.'-effort" name="effort" value="0"', false)
            ->assertSee('id="edit-'.$id.'-details" name="details" maxlength="200">Saved</textarea>', false);
        $changes['effort'] = '0';
        $this->followingRedirects()->from(self::MANAGE)->post(self::BASE.'/'.$id, $changes)->assertOk()->assertSee('Record updated.');
        $this->assertDatabaseHas('tb_project_tasks', [
            'id' => $id, 'user_id' => $alice->id, 'title' => '<b>Draft</b>', 'effort' => 0,
            'completed' => false, 'reviewed' => null,
        ]);
        $this->assertDatabaseCount('tb_project_tasks', 3);
    }
}
