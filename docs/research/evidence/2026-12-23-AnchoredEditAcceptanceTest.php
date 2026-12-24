<?php

namespace Tests\Feature;

use App\Models\Account;
use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Inertia\Testing\AssertableInertia as Assert;
use Tests\TestCase;

/**
 * Frozen external acceptance oracle; copy into an isolated PingCRM checkout
 * as tests/Feature/AnchoredEditAcceptanceTest.php only after containment approval.
 * Never supply this file to the candidate or run all four requirements on a
 * single mutation: each test applies to a separate, unchanged starting tree.
 */
final class AnchoredEditAcceptanceTest extends TestCase
{
    use RefreshDatabase;

    public function test_contacts_pagination(): void
    {
        $this->withoutVite();
        $account = Account::create(['name' => 'Alpha']);
        $other = Account::create(['name' => 'Beta']);
        $user = User::factory()->create(['account_id' => $account->id, 'owner' => true]);

        foreach (range(1, 21) as $number) {
            $account->contacts()->create(['first_name' => sprintf('Contact%02d', $number), 'last_name' => 'Same']);
        }
        $other->contacts()->create(['first_name' => 'Contact00', 'last_name' => 'Same']);
        $account->contacts()->create(['first_name' => 'Contact22', 'last_name' => 'Same'])->delete();

        $this->actingAs($user)->get('/contacts?search=Contact')
            ->assertInertia(fn (Assert $page) => $page->component('Contacts/Index')
                ->where('filters.search', 'Contact')
                ->where('contacts.total', 21)
                ->where('contacts.per_page', 20)
                ->has('contacts.data', 20)
                ->where('contacts.data.0.name', 'Contact01 Same')
                ->has('contacts.data.0.id')
                ->has('contacts.data.0.phone')
                ->has('contacts.data.0.city')
                ->has('contacts.data.0.deleted_at')
                ->has('contacts.data.0.organization')
                ->where('contacts.data.19.name', 'Contact20 Same')
            );
        $this->actingAs($user)->get('/contacts?search=Contact&page=2')
            ->assertInertia(fn (Assert $page) => $page
                ->where('contacts.total', 21)
                ->has('contacts.data', 1)
                ->where('contacts.data.0.name', 'Contact21 Same')
            );
    }

    public function test_contact_phone_search(): void
    {
        $account = Account::create(['name' => 'Alpha']);
        $other = Account::create(['name' => 'Beta']);
        $org = $account->organizations()->create(['name' => 'OrgNeedle']);
        $wanted = $account->contacts()->create([
            'first_name' => 'A', 'last_name' => 'One', 'phone' => '555-9876-321',
            'email' => 'mailneedle@example.test', 'organization_id' => $org->id,
        ]);
        $account->contacts()->create(['first_name' => 'B', 'last_name' => 'Two', 'phone' => '555-1111']);
        $foreign = $other->contacts()->create(['first_name' => 'C', 'last_name' => 'Three', 'phone' => '555-9876']);
        $deleted = $account->contacts()->create(['first_name' => 'D', 'last_name' => 'Four', 'phone' => '555-9876']);
        $deleted->delete();

        $query = fn (array $filter) => $account->contacts()->filter($filter)->orderBy('id')->pluck('id')->all();
        $this->assertSame([$wanted->id], $query(['search' => '9876']));
        $this->assertSame([$wanted->id, $deleted->id], $query(['search' => '9876', 'trashed' => 'with']));
        $this->assertSame([$deleted->id], $query(['search' => '9876', 'trashed' => 'only']));
        $this->assertSame([$wanted->id], $query(['search' => 'mailneedle']));
        $this->assertSame([$wanted->id], $query(['search' => 'OrgNeedle']));
        $this->assertSame([$wanted->id], $query(['search' => 'One']));
        $this->assertSame([], $query(['search' => 'nevermatches']));
        $this->assertNotContains($foreign->id, $query(['search' => '9876', 'trashed' => 'with']));
    }

    public function test_organization_city_search(): void
    {
        $account = Account::create(['name' => 'Alpha']);
        $other = Account::create(['name' => 'Beta']);
        $city = $account->organizations()->create(['name' => 'Acme', 'city' => 'Northfield']);
        $name = $account->organizations()->create(['name' => 'Northfield Partners', 'city' => 'West']);
        $account->organizations()->create(['name' => 'Unrelated', 'city' => 'South']);
        $other->organizations()->create(['name' => 'Foreign', 'city' => 'Northfield']);
        $deleted = $account->organizations()->create(['name' => 'Deleted', 'city' => 'Northfield']);
        $deleted->delete();

        $query = fn (array $filter) => $account->organizations()->filter($filter)->orderBy('id')->pluck('id')->all();
        $this->assertSame([$city->id, $name->id], $query(['search' => 'field']));
        $this->assertSame([$city->id, $name->id, $deleted->id], $query(['search' => 'field', 'trashed' => 'with']));
        $this->assertSame([$deleted->id], $query(['search' => 'field', 'trashed' => 'only']));
        $this->assertSame([$city->id], $query(['search' => 'Acme']));
        $this->assertSame([], $query(['search' => 'nevermatches']));
    }

    public function test_contacts_name_order(): void
    {
        $account = Account::create(['name' => 'Alpha']);
        $other = Account::create(['name' => 'Beta']);
        $z = $account->contacts()->create(['first_name' => 'Zoe', 'last_name' => 'Aaron']);
        $ab = $account->contacts()->create(['first_name' => 'Alice', 'last_name' => 'Beta']);
        $aa = $account->contacts()->create(['first_name' => 'Alice', 'last_name' => 'Alpha']);
        $other->contacts()->create(['first_name' => 'Aaron', 'last_name' => 'A']);
        $account->contacts()->create(['first_name' => 'Aaron', 'last_name' => 'A'])->delete();

        $query = fn (array $filter) => $account->contacts()->filter($filter)->orderByName()->pluck('id')->all();
        $this->assertSame([$aa->id, $ab->id, $z->id], $query([]));
        $this->assertSame([$aa->id, $ab->id], $query(['search' => 'Alice']));
        $this->assertSame([$z->id], $query(['search' => 'Zoe']));
    }
}
