<script lang="ts">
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

  $effect(() => {
    load();
  });
</script>

<div class="flex max-w-3xl flex-col gap-4">
  <div class="flex items-center justify-between">
    <h1 class="text-2xl font-semibold tracking-tight">Network Info</h1>
    <button
      class="rounded-md border border-border px-3 py-2 text-sm"
      type="button"
      data-testid="network-refresh"
      onclick={() => load()}
    >
      Refresh
    </button>
  </div>

  {#if error}
    <p class="text-sm text-red-600" role="alert" data-testid="network-error">{error}</p>
  {/if}

  <section class="flex flex-col gap-1">
    <h2 class="text-sm font-semibold">Public IP</h2>
    <p class="font-mono text-sm" data-testid="public-ip">
      {checking ? 'checking…' : (ip ?? 'unavailable')}
    </p>
  </section>

  {#if info}
    <section class="flex flex-col gap-1">
      <h2 class="text-sm font-semibold">Addresses</h2>
      <ul class="flex flex-col gap-1 font-mono text-sm">
        {#each info.addresses as address (address.interface + address.address)}
          <li data-testid="address-row">{address.address} on {address.interface}</li>
        {/each}
      </ul>
    </section>

    <section class="flex flex-col gap-1">
      <h2 class="text-sm font-semibold">Interfaces</h2>
      <ul class="flex flex-col gap-1 font-mono text-sm">
        {#each info.interfaces as link (link.name)}
          <li data-testid="interface-row">
            {link.name}
            <span class="text-muted">{link.state}</span>
            {#if link.mac}
              <span class="text-muted">{link.mac}</span>
            {/if}
          </li>
        {/each}
      </ul>
    </section>

    <section class="flex flex-col gap-1">
      <h2 class="text-sm font-semibold">Gateway</h2>
      <p class="font-mono text-sm" data-testid="gateway">{info.gateway ?? 'none'}</p>
    </section>

    <section class="flex flex-col gap-1">
      <h2 class="text-sm font-semibold">DNS servers</h2>
      <ul class="flex flex-col gap-1 font-mono text-sm">
        {#each info.dns as server (server)}
          <li data-testid="dns-server">{server}</li>
        {/each}
      </ul>
    </section>

    <section class="flex flex-col gap-1">
      <h2 class="text-sm font-semibold">Tailscale</h2>
      <p class="font-mono text-sm" data-testid="tailscale">{tailscaleText(info.tailscale)}</p>
    </section>
  {/if}
</div>
