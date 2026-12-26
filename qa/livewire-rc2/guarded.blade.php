<?php

use App\Concerns\PasswordValidationRules;
use App\Models\TinyBuilder\ProjectTask;
use Illuminate\Database\QueryException;
use Illuminate\Support\Facades\Auth;
use Livewire\Component;

new class extends Component {
    use PasswordValidationRules;

    public string $password = '';

    /**
     * Delete the currently authenticated user.
     */
    public function deleteUser(): void
    {
        $this->validate([
            'password' => $this->currentPasswordRules(),
        ]);

        $guard = Auth::guard('web');
        $user = $guard->user();
        $ownsTasks = fn () => ProjectTask::where('user_id', $user->getKey())->exists();
        $message = 'Delete your owned tasks before deleting your account.';
        if ($ownsTasks()) {
            $this->addError('account_deletion', $message);
            return;
        }

        try {
            $deleted = $user->delete();
        } catch (QueryException $error) {
            // A task may have appeared since the check. Propagate unrelated failures.
            if ($user->getConnection()->getDriverName() !== 'sqlite'
                || ($error->errorInfo[1] ?? null) !== 19
                || !str_contains($error->errorInfo[2] ?? '', 'FOREIGN KEY constraint failed')
                || $error->getSql() !== 'delete from "users" where "id" = ?'
                || $error->getBindings() !== [$user->getKey()]
                || !$ownsTasks()) {
                throw $error;
            }
            $this->addError('account_deletion', $message);
            return;
        }

        if ($deleted !== true || $user->newQuery()->whereKey($user->getKey())->exists()) {
            $this->addError('account_deletion', 'Account deletion was cancelled.');
            return;
        }

        // Disposable fixture only. CurrentDeviceLogout clears this login without
        // rotating the deleted user's remember token through a model save.
        $guard->logoutCurrentDevice();
        session()->invalidate();
        session()->regenerateToken();

        $this->redirect('/', navigate: true);
    }
}; ?>

<flux:modal name="confirm-user-deletion" :show="$errors->isNotEmpty()" focusable class="max-w-lg">
    <form method="POST" wire:submit="deleteUser" class="space-y-6">
        <div>
            <flux:heading size="lg">{{ __('Are you sure you want to delete your account?') }}</flux:heading>

            <flux:subheading>
                {{ __('Owned tasks prevent account deletion. Remove them first, then confirm permanent deletion with your password.') }}
            </flux:subheading>
        </div>

        @error('account_deletion')
            <p role="alert">{{ $message }}</p>
        @enderror

        <flux:input wire:model="password" :label="__('Password')" type="password" viewable />

        <div class="flex justify-end space-x-2 rtl:space-x-reverse">
            <flux:modal.close>
                <flux:button variant="filled">{{ __('Cancel') }}</flux:button>
            </flux:modal.close>

            <flux:button variant="danger" type="submit" data-test="confirm-delete-user-button">
                {{ __('Delete account') }}
            </flux:button>
        </div>
    </form>
</flux:modal>
