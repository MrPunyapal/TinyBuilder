<?php

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Auth\Events\Logout;
use Illuminate\Database\QueryException;
use Illuminate\Foundation\Testing\DatabaseTransactions;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Livewire\Livewire;
use Tests\TestCase;

final class DeletionTest extends TestCase
{
    use DatabaseTransactions;

    private const MODAL = 'pages::settings.delete-user-modal';

    public function test_valid_password_without_tasks_deletes_and_signs_out(): void
    {
        $user = User::factory()->create();
        Auth::guard('web')->login($user);
        Livewire::test(self::MODAL)->set('password', 'password')
            ->call('deleteUser')->assertHasNoErrors()->assertRedirect('/');

        $this->assertModelMissing($user);
        $this->assertGuest('web');
    }

    public function test_wrong_password_keeps_account_and_login(): void
    {
        $user = User::factory()->create();
        Auth::guard('web')->login($user);
        $modal = Livewire::test(self::MODAL)->set('password', 'wrong-password');
        $session = session()->getId();
        $modal->call('deleteUser')->assertHasErrors(['password']);

        $this->assertModelExists($user);
        $this->assertAuthenticatedAs($user, 'web');
        $this->assertSame($session, session()->getId());
    }

    // Proposed app policy. The pinned starter logs out before attempting deletion.
    // A database exception or logout is a failure even when the foreign key protects the rows.
    public function test_owned_tasks_require_a_handled_refusal_before_logout(): void
    {
        $this->assertSame(1, (int) DB::scalar('PRAGMA foreign_keys'));
        $owner = User::factory()->create();
        $other = User::factory()->create();
        foreach ([$owner, $other] as $user) {
            DB::table('tb_project_tasks')->insert([
                'user_id' => $user->id, 'title' => 'Fixture', 'completed' => false,
            ]);
        }
        $rows = fn () => DB::table('tb_project_tasks')->orderBy('id')->get()->toJson();
        $before = $rows();
        Auth::guard('web')->login($owner);
        $modal = Livewire::test(self::MODAL)->set('password', 'password');
        $session = session()->getId();
        $restricted = false;
        $loggedOut = false;
        Event::listen(Logout::class, function (Logout $event) use (&$loggedOut) {
            if ($event->guard === 'web') {
                $loggedOut = true;
            }
        });
        try {
            $modal->call('deleteUser');
        } catch (QueryException $error) {
            if (($error->errorInfo[1] ?? null) !== 19 ||
                !str_contains($error->getMessage(), 'FOREIGN KEY constraint failed')) {
                throw $error;
            }
            $restricted = true;
        } finally {
            $state = [
                'foreign_key_exception' => $restricted,
                'logout_avoided' => !$loggedOut,
                'owner_exists' => $owner->fresh() !== null,
                'other_exists' => $other->fresh() !== null,
                'both_rows_unchanged' => $before === $rows(),
                'owner_authenticated' => Auth::guard('web')->id() === $owner->id,
                'session_id_preserved' => session()->getId() === $session,
            ];
            fwrite(STDERR, 'Owned delete (Livewire test context) '.json_encode($state).PHP_EOL);
        }

        $this->assertFalse($restricted, 'Starter attempted a restricted delete. Review logout and modal policy.');
        $this->assertNotContains(false, array_slice($state, 1));
        $modal->assertHasErrors(['account_deletion'])
            ->assertHasNoErrors(['password'])
            ->assertSee('Delete your owned tasks before deleting your account.');
    }
}
