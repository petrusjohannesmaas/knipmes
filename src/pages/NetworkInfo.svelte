<script lang="ts">
  import type { Component } from 'svelte';
  import { Globe, RefreshCw, Router, Shield, Waypoints } from '@lucide/svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Alert from '$lib/components/ui/Alert.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import CardContent from '$lib/components/ui/CardContent.svelte';
  import CardHeader from '$lib/components/ui/CardHeader.svelte';
  import Stat from '$lib/components/ui/Stat.svelte';
  import { networkInfo, publicIp, type NetworkInfo, type Tailscale } from '$lib/api';

  let info = $state<NetworkInfo | null>(null);
  let ip = $state<string | null>(null);
  let checking = $state(true);
  let error = $state('');

  async function load() {
    error = '';
    checking = true;
    const check = publicIp()
      .then((value) => {
        ip = value;
      })
      .catch((problem) => {
        error = String(problem);
      })
      .finally(() => {
        checking = false;
      });
    const details = networkInfo()
      .then((value) => {
        info = value;
      })
      .catch((problem) => {
        error = String(problem);
      });
    await Promise.all([check, details]);
  }

  function tailscaleText(tailscale: Tailscale): string {
    if (tailscale.state === 'Connected') return `Connected ${tailscale.ip}`;
    if (tailscale.state === 'Disconnected') return 'Disconnected';
    return 'Not installed';
  }

  function stateVariant(state: string): 'success' | 'destructive' | 'secondary' {
    if (state === 'UP') return 'success';
    if (state === 'DOWN') return 'destructive';
    return 'secondary';
  }

  $effect(() => {
    load();
  });
</script>

<div class="flex flex-col gap-6">
  <PageHeader
    title="Network Info"
    description="The addresses, interfaces, gateway and DNS servers this machine uses."
  >
    {#snippet actions()}
      <Button variant="outline" data-testid="network-refresh" onclick={() => load()}>
        <RefreshCw />
        Refresh
      </Button>
    {/snippet}
  </PageHeader>

  {#if error}
    <Alert variant="error" data-testid="network-error">{error}</Alert>
  {/if}

  {#snippet metric(label: string, icon: Component, value: string, testid: string)}
    {@const TileIcon = icon}
    <div class="rounded-xl border border-border bg-card p-4 shadow-sm">
      <div class="flex items-center justify-between gap-2">
        <p class="text-[11px] font-semibold uppercase tracking-wider text-muted-foreground">
          {label}
        </p>
        <TileIcon class="size-4 shrink-0 text-muted-foreground" />
      </div>
      <p
        class="mt-2 break-words font-mono text-2xl font-semibold leading-tight tracking-tight tabular-nums"
        data-testid={testid}
      >{value}</p>
    </div>
  {/snippet}

  <section class="grid gap-3 sm:grid-cols-2 xl:grid-cols-4" aria-label="Network summary">
    {@render metric(
      'Public IP',
      Globe,
      checking ? 'checking…' : (ip ?? 'unavailable'),
      'public-ip',
    )}
    {@render metric('Gateway', Router, info ? (info.gateway ?? 'none') : '…', 'gateway')}
    {@render metric('Tailscale', Shield, info ? tailscaleText(info.tailscale) : '…', 'tailscale')}
    <Stat label="Addresses" value={info ? info.addresses.length : '…'} icon={Waypoints} />
  </section>

  {#if info}
    <div class="grid items-start gap-6 lg:grid-cols-2 xl:grid-cols-3">
      <Card>
        <CardHeader title="Addresses" description="IPv4 and IPv6 addresses on each interface." />
        <CardContent class="p-0">
          {#if info.addresses.length > 0}
            <ul class="divide-y divide-border border-t border-border">
              {#each info.addresses as address (address.interface + address.address)}
                <li
                  class="px-5 py-3 font-mono text-sm"
                  data-testid="address-row"
                >{address.address} on {address.interface}</li>
              {/each}
            </ul>
          {:else}
            <p class="border-t border-border px-5 py-4 text-sm text-muted-foreground">
              No addresses reported.
            </p>
          {/if}
        </CardContent>
      </Card>

      <Card>
        <CardHeader
          title="Interfaces"
          description="Link state and MAC address for each interface."
        />
        <CardContent class="p-0">
          {#if info.interfaces.length > 0}
            <ul class="divide-y divide-border border-t border-border">
              {#each info.interfaces as link (link.name)}
                <li
                  class="flex items-center justify-between gap-3 px-5 py-3"
                  data-testid="interface-row"
                >
                  <div class="flex min-w-0 items-center gap-2">
                    <span class="truncate font-mono text-sm font-medium">{link.name}</span>
                    <Badge variant={stateVariant(link.state)}>{link.state}</Badge>
                  </div>
                  {#if link.mac}
                    <span class="shrink-0 font-mono text-xs text-muted-foreground">{link.mac}</span>
                  {/if}
                </li>
              {/each}
            </ul>
          {:else}
            <p class="border-t border-border px-5 py-4 text-sm text-muted-foreground">
              No interfaces reported.
            </p>
          {/if}
        </CardContent>
      </Card>

      <Card>
        <CardHeader title="DNS servers" description="The resolvers this machine queries." />
        <CardContent class="p-0">
          {#if info.dns.length > 0}
            <ul class="divide-y divide-border border-t border-border">
              {#each info.dns as server (server)}
                <li class="px-5 py-3 font-mono text-sm" data-testid="dns-server">{server}</li>
              {/each}
            </ul>
          {:else}
            <p class="border-t border-border px-5 py-4 text-sm text-muted-foreground">
              No DNS servers reported.
            </p>
          {/if}
        </CardContent>
      </Card>
    </div>
  {/if}
</div>
