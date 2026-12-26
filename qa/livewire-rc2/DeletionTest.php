<?php

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Auth\Events\CurrentDeviceLogout;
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

    private array $logouts = [];

    protected function setUp(): void
    {
        parent::setUp();
        Event::listen([Logout::class, CurrentDeviceLogout::class], function ($event) {
            if ($event->guard === 'web') {
                $this->logouts[] = $event::class;
            }
        });
    }

    public function test_valid_password_without_tasks_deletes_and_signs_out(): void
    {
        $user = User::factory()->create(['remember_token' => 'fixture-remember-token']);
        $this->assertNotEmpty($user->fresh()->getRememberToken());
        Auth::guard('web')->login($user);
        $session = session()->getId();
        $csrf = session()->token();
        Livewire::test(self::MODAL)->set('password', 'password')
            ->call('deleteUser')->assertHasNoErrors()->assertRedirect('/');

        $this->assertModelMissing($user);
        $this->assertDatabaseMissing('users', ['email' => $user->email]);
        $this->assertGuest('web');
        $this->assertSame([CurrentDeviceLogout::class], $this->logouts);
        $this->assertNotSame($session, session()->getId());
        $this->assertNotEmpty(session()->token());
        $this->assertNotSame($csrf, session()->token());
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
        $this->assertSame([], $this->logouts);
    }

    public function test_original_reproduces_observed_failure(): void
    {
        $this->ownedDeletion(true);
    }

    public function test_owned_tasks_require_a_handled_refusal_before_logout(): void
    {
        $this->ownedDeletion(false);
    }

    private function ownedDeletion(bool $original): void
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
        try {
            $modal->call('deleteUser');
        } catch (QueryException $error) {
            if (($error->errorInfo[1] ?? null) !== 19 ||
                !str_contains($error->getMessage(), 'FOREIGN KEY constraint failed') ||
                $error->getSql() !== 'delete from "users" where "id" = ?' ||
                $error->getBindings() !== [$owner->id]) {
                throw $error;
            }
            $restricted = true;
        } finally {
            $state = [
                'foreign_key_exception' => $restricted,
                'logout_avoided' => $this->logouts === [],
                'owner_exists' => $owner->fresh() !== null,
                'other_exists' => $other->fresh() !== null,
                'both_rows_unchanged' => $before === $rows(),
                'owner_authenticated' => Auth::guard('web')->id() === $owner->id,
                'session_id_preserved' => session()->getId() === $session,
            ];
            fwrite(STDERR, 'Owned delete (Livewire test context) '.json_encode($state).PHP_EOL);
        }

        if ($original) {
            // #66 run 51951165220, job 160623195006. This is a negative control.
            $this->assertSame([Logout::class], $this->logouts);
            $this->assertSame([
                'foreign_key_exception' => true,
                'logout_avoided' => false,
                'owner_exists' => true,
                'other_exists' => true,
                'both_rows_unchanged' => true,
                'owner_authenticated' => false,
                'session_id_preserved' => false,
            ], $state);
            return;
        }

        $this->assertFalse($restricted, 'Starter attempted a restricted delete. Review logout and modal policy.');
        $this->assertNotContains(false, array_slice($state, 1));
        $modal->assertHasErrors(['account_deletion'])
            ->assertHasNoErrors(['password'])
            ->assertSee('Delete your owned tasks before deleting your account.');
    }

    public function test_cancelled_delete_preserves_login(): void
    {
        $this->interruptedDelete(false);
    }

    public function test_task_added_during_delete_preserves_login(): void
    {
        $this->interruptedDelete(true);
    }

    public function test_unrelated_foreign_key_failure_propagates(): void
    {
        // This extra reference lives only inside the test transaction.
        $user = User::factory()->create();
        DB::statement('CREATE TABLE qa_other (user_id INTEGER REFERENCES users(id) ON DELETE RESTRICT)');
        DB::table('qa_other')->insert(['user_id' => $user->id]);
        Auth::guard('web')->login($user);
        $modal = Livewire::test(self::MODAL)->set('password', 'password');
        $session = session()->getId();
        try {
            $modal->call('deleteUser');
            $this->fail('An unrelated foreign key restriction was swallowed.');
        } catch (QueryException $error) {
            $this->assertSame(19, $error->errorInfo[1]);
            $this->assertStringContainsString('FOREIGN KEY constraint failed', $error->getMessage());
            $this->assertSame('delete from "users" where "id" = ?', $error->getSql());
            $this->assertSame([$user->id], $error->getBindings());
        }
        $this->assertModelExists($user);
        $this->assertAuthenticatedAs($user, 'web');
        $this->assertSame($session, session()->getId());
        $this->assertSame([], $this->logouts);
    }

    private function interruptedDelete(bool $insertTask): void
    {
        $user = User::factory()->create();
        Auth::guard('web')->login($user);
        $modal = Livewire::test(self::MODAL)->set('password', 'password');
        $session = session()->getId();
        User::deleting(function (User $account) use ($insertTask) {
            if (!$insertTask) {
                return false;
            }
            DB::table('tb_project_tasks')->insert([
                'user_id' => $account->id, 'title' => 'Late task', 'completed' => false,
            ]);
        });
        $modal->call('deleteUser')->assertHasErrors(['account_deletion'])
            ->assertHasNoErrors(['password'])
            ->assertSee($insertTask ? 'Delete your owned tasks before deleting your account.' : 'Account deletion was cancelled.');
        $this->assertModelExists($user);
        $this->assertSame($insertTask, DB::table('tb_project_tasks')->where('user_id', $user->id)->exists());
        $this->assertAuthenticatedAs($user, 'web');
        $this->assertSame($session, session()->getId());
        $this->assertSame([], $this->logouts);
    }
}
