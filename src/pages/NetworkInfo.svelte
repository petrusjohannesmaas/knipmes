<script lang="ts">
  import type { Component } from 'svelte';
  import { Globe, Laptop, RefreshCw, Router, Shield } from '@lucide/svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Alert from '$lib/components/ui/Alert.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import CardContent from '$lib/components/ui/CardContent.svelte';
  import CardHeader from '$lib/components/ui/CardHeader.svelte';
  import { cn } from '$lib/utils';
  import {
    networkInfo,
    publicIp,
    type NetAddress,
    type NetInterface,
    type NetworkInfo,
    type Tailscale,
  } from '$lib/api';

  let info = $state<NetworkInfo | null>(null);
  let ip = $state<string | null>(null);
  let checking = $state(true);
  let error = $state('');

  // The first IPv4 address that is not loopback names this machine on the LAN.
  const localAddress = $derived(
    info?.addresses.find(
      (entry) => !entry.address.includes(':') && !entry.address.startsWith('127.'),
    ) ?? null,
  );

  // Each interface with the addresses it holds. An address on an interface
  // the link list did not report still shows, under its own name.
  const links = $derived.by(() => {
    if (!info) return [];
    const byName = new Map<string, { link: NetInterface; addresses: NetAddress[] }>();
    for (const link of info.interfaces) byName.set(link.name, { link, addresses: [] });
    for (const entry of info.addresses) {
      if (!byName.has(entry.interface)) {
        byName.set(entry.interface, {
          link: { name: entry.interface, state: 'UNKNOWN', mac: null },
          addresses: [],
        });
      }
      byName.get(entry.interface)!.addresses.push(entry);
    }
    return [...byName.values()];
  });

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

  {#snippet hop(label: string, icon: Component, value: string, testid: string | null, live: boolean)}
    {@const HopIcon = icon}
    <div class="relative z-10 flex min-w-0 flex-col items-center gap-2 text-center">
      <span
        class={cn(
          'flex size-11 items-center justify-center rounded-full border bg-card shadow-sm',
          live ? 'border-primary/40 text-primary' : 'border-border text-muted-foreground',
        )}
      >
        <HopIcon class="size-5" />
      </span>
      <span class="text-xs text-muted-foreground">{label}</span>
      <span
        class="max-w-full break-all font-mono text-sm font-semibold tabular-nums"
        data-testid={testid}>{value}</span
      >
    </div>
  {/snippet}

  <Card>
    <CardHeader
      title="Route to the internet"
      description="This machine's LAN address, the gateway it sends traffic through, and the address the internet sees."
    />
    <CardContent class="pt-0">
      <section
        class="grid gap-6 rounded-lg border border-border bg-muted/30 px-4 py-6 md:grid-cols-[1fr_1fr_1fr_auto]"
        aria-label="Network summary"
      >
        <div class="relative grid grid-cols-3 gap-4 md:col-span-3">
          <!-- The line the hops sit on. It runs between the first and last icon centres. -->
          <span
            class="absolute left-[16.67%] right-[16.67%] top-[22px] h-px bg-border"
            aria-hidden="true"
          ></span>
          {@render hop(
            'This machine',
            Laptop,
            info ? (localAddress?.address ?? 'no IPv4') : '…',
            null,
            localAddress !== null,
          )}
          {@render hop(
            'Gateway',
            Router,
            info ? (info.gateway ?? 'none') : '…',
            'gateway',
            !!info?.gateway,
          )}
          {@render hop(
            'Public IP',
            Globe,
            checking ? 'checking…' : (ip ?? 'unavailable'),
            'public-ip',
            !checking && ip !== null,
          )}
        </div>
        <div class="border-t border-dashed border-border pt-6 md:border-l md:border-t-0 md:pl-6 md:pt-0">
          {@render hop(
            'Tailscale',
            Shield,
            info ? tailscaleText(info.tailscale) : '…',
            'tailscale',
            info?.tailscale.state === 'Connected',
          )}
        </div>
      </section>
    </CardContent>
  </Card>

  {#if info}
    <div class="grid items-start gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
      <Card class="overflow-hidden">
        <CardHeader
          title="Interfaces"
          description="Link state, MAC address and the addresses on each interface."
        />
        {#if links.length > 0}
          <ul class="divide-y divide-border border-t border-border">
            {#each links as { link, addresses } (link.name)}
              <li class="px-5 py-3.5" data-testid="interface-row">
                <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
                  <div class="flex min-w-0 items-center gap-2">
                    <span class="truncate font-mono text-sm font-semibold">{link.name}</span>
                    <Badge variant={stateVariant(link.state)}>{link.state}</Badge>
                  </div>
                  {#if link.mac}
                    <span class="font-mono text-xs text-muted-foreground">{link.mac}</span>
                  {/if}
                </div>
                {#if addresses.length > 0}
                  <ul class="mt-2 flex flex-wrap gap-1.5">
                    {#each addresses as entry (entry.address)}
                      <li
                        class="rounded-md border border-border bg-muted/40 px-2 py-0.5 font-mono text-xs"
                        data-testid="address-row"
                        title={`${entry.address} on ${entry.interface}`}
                      >{entry.address}</li>
                    {/each}
                  </ul>
                {:else}
                  <p class="mt-1 text-xs text-muted-foreground">No addresses</p>
                {/if}
              </li>
            {/each}
          </ul>
        {:else}
          <p class="border-t border-border px-5 py-4 text-sm text-muted-foreground">
            No interfaces reported.
          </p>
        {/if}
      </Card>

      <Card class="overflow-hidden">
        <CardHeader title="DNS servers" description="The resolvers this machine queries, in order." />
        {#if info.dns.length > 0}
          <ol class="divide-y divide-border border-t border-border">
            {#each info.dns as server, index (server)}
              <li class="flex items-center gap-3 px-5 py-3">
                <span class="w-4 text-right font-mono text-xs text-muted-foreground">{index + 1}</span>
                <span class="font-mono text-sm" data-testid="dns-server">{server}</span>
              </li>
            {/each}
          </ol>
        {:else}
          <p class="border-t border-border px-5 py-4 text-sm text-muted-foreground">
            No DNS servers reported.
          </p>
        {/if}
      </Card>
    </div>
  {/if}
</div>
