<?php

declare(strict_types=1);

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Route;
use Tests\TestCase;

/** Diagnostic controls only; do not replace the independent acceptance oracle. */
final class ToolFirstBladeDiagnosticsTest extends TestCase
{
    use RefreshDatabase;

    private function nativeRoutes(): void
    {
        Route::middleware('web')->post('/tb-native-validation', function (Request $request) {
            $request->validate(['title' => ['required'], 'completed' => ['required', 'boolean']]);
            return response()->noContent();
        });
        Route::middleware('web')->get('/tb-native-validation', function (Request $request) {
            return response()->json([
                'has_errors' => $request->session()->has('errors'),
                'any_errors' => $request->session()->get('errors')?->any() ?? false,
                'shared_errors' => view()->shared('errors')?->any() ?? false,
                'old_title' => $request->old('title'),
            ]);
        });
    }

    public function test_native_validation_redirect_with_intermediate_session_assertion(): void
    {
        $this->nativeRoutes();
        $this->from('/tb-native-validation')->post('/tb-native-validation', ['title' => 'Retain title', 'completed' => 'invalid'])
            ->assertRedirect('/tb-native-validation')->assertSessionHasErrors('completed');
        $response = $this->get('/tb-native-validation')->assertOk();
        fwrite(STDOUT, 'NATIVE_INTERMEDIATE: '.json_encode($response->json()).PHP_EOL);
    }

    public function test_native_validation_automatic_redirect_chain(): void
    {
        $this->nativeRoutes();
        $response = $this->followingRedirects()->from('/tb-native-validation')->post('/tb-native-validation', ['title' => 'Retain title', 'completed' => 'invalid'])->assertOk();
        fwrite(STDOUT, 'NATIVE_FOLLOW: '.json_encode($response->json()).PHP_EOL);
    }

    public function test_generated_validation_automatic_redirect_chain(): void
    {
        $user = User::factory()->create();
        $response = $this->actingAs($user, 'web')->followingRedirects()->from('/tinybuilder/project-tasks/manage')
            ->post('/tinybuilder/project-tasks', ['title' => 'Retain title', 'completed' => 'invalid'])->assertOk();
        fwrite(STDOUT, 'GENERATED_FOLLOW: '.json_encode([
            'error_feedback' => str_contains($response->getContent(), 'Please correct the errors'),
            'old_input' => str_contains($response->getContent(), 'value="Retain title"'),
        ]).PHP_EOL);
    }
}
