<script lang="ts">
  import { ArrowRight, CircleCheck, LoaderCircle, TriangleExclamationPoint } from '@lucide/svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Alert from '$lib/components/ui/Alert.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import EmptyState from '$lib/components/ui/EmptyState.svelte';
  import { cn } from '$lib/utils';
  import { toolchains, type Installed, type Toolchain } from '$lib/api';

  let rows = $state<Toolchain[]>([]);
  let error = $state('');
  let loading = $state(true);

  const warnCount = $derived(rows.filter((row) => row.warn).length);

  function installedText(installed: Installed): string {
    return installed.state === 'Version' ? installed.version : 'Not installed';
  }

  function parts(version: string): number[] {
    return version
      .replace(/^v/, '')
      .split('.')
      .map((part) => Number.parseInt(part, 10));
  }

  /** The index of the first version part that differs, or -1 when none do. */
  function firstDifference(installed: string, latest: string): number {
    const a = parts(installed);
    const b = parts(latest);
    for (let index = 0; index < Math.max(a.length, b.length); index++) {
      if ((a[index] ?? 0) !== (b[index] ?? 0)) return index;
    }
    return -1;
  }

  /** How far behind latest an installed version is, in words. */
  function behindText(installed: string, latest: string): string {
    const index = firstDifference(installed, latest);
    if (index < 0) return '';
    const gap = (parts(latest)[index] ?? 0) - (parts(installed)[index] ?? 0);
    const kind = ['major', 'minor', 'patch'][index] ?? 'patch';
    if (kind === 'patch') return gap === 1 ? 'One patch release behind' : `${gap} patch releases behind`;
    return gap === 1 ? `One ${kind} version behind` : `${gap} ${kind} versions behind`;
  }

  /** The latest version split where it starts to differ from the installed one. */
  function splitLatest(installed: Installed, latest: string): { same: string; changed: string } {
    if (installed.state !== 'Version') return { same: latest, changed: '' };
    const index = firstDifference(installed.version, latest);
    if (index < 0) return { same: latest, changed: '' };
    const pieces = latest.split('.');
    const same = pieces.slice(0, index).join('.');
    const changed = pieces.slice(index).join('.');
    return { same: same === '' ? '' : `${same}.`, changed };
  }

  $effect(() => {
    toolchains()
      .then((list) => {
        rows = list;
      })
      .catch((problem) => {
        error = String(problem);
      })
      .finally(() => {
        loading = false;
      });
  });
</script>

<div class="flex flex-col gap-6">
  <PageHeader
    title="Toolchains"
    description="Installed languages and the latest versions available upstream."
  >
    {#snippet actions()}
      {#if warnCount > 0}
        <Badge variant="warning" data-testid="toolchain-updates">
          <TriangleExclamationPoint class="size-3" />
          {warnCount} update{warnCount === 1 ? '' : 's'} available
        </Badge>
      {:else if !loading}
        <Badge variant="secondary" data-testid="toolchain-updates">
          <CircleCheck class="size-3" />
          All up to date
        </Badge>
      {/if}
    {/snippet}
  </PageHeader>

  {#if error}
    <Alert variant="error" data-testid="toolchain-error">{error}</Alert>
  {/if}

  <Card class="overflow-hidden">
    {#if loading}
      <EmptyState
        title="Checking toolchains"
        description="Reading the installed versions and asking endoflife.date for the latest."
        icon={LoaderCircle}
      />
    {:else if rows.length === 0}
      <EmptyState
        title="No toolchains found"
        description="Node, Rust, Python and Go were not found on this machine."
      />
    {:else}
      <div
        class="hidden grid-cols-[9rem_11rem_2rem_minmax(0,1fr)_11rem] items-center gap-x-4 border-b border-border px-6 py-2.5 text-xs font-medium text-muted-foreground md:grid"
        aria-hidden="true"
      >
        <span>Language</span>
        <span>Installed</span>
        <span></span>
        <span>Latest release</span>
        <span class="text-right">Status</span>
      </div>
      <ul class="divide-y divide-border">
        {#each rows as row (row.name)}
          {@const split = row.latest ? splitLatest(row.installed, row.latest) : null}
          <li
            class="grid grid-cols-[9rem_11rem_2rem_minmax(0,1fr)_11rem] items-center gap-x-4 px-6 py-5"
            data-testid="toolchain-row"
          >
            <span class="text-base font-semibold" data-testid="toolchain-name">{row.name}</span>

            <span
              class={cn(
                'font-mono tabular-nums',
                row.installed.state === 'Version'
                  ? 'text-2xl font-semibold tracking-tight'
                  : 'text-sm text-muted-foreground',
              )}
              data-testid="toolchain-installed">{installedText(row.installed)}</span
            >

            <ArrowRight class="size-4 text-muted-foreground/60" aria-hidden="true" />

            <span class="flex flex-col gap-0.5">
              <span
                class="font-mono text-2xl font-semibold tracking-tight tabular-nums text-muted-foreground"
                data-testid="toolchain-latest"
                >{#if split}{split.same}<span class={cn(row.warn && 'text-warning')}
                    >{split.changed}</span
                  >{:else}unknown{/if}</span
              >
              {#if row.warn && row.installed.state === 'Version' && row.latest}
                <span class="text-xs text-muted-foreground">
                  {behindText(row.installed.version, row.latest)}
                </span>
              {/if}
            </span>

            <span class="flex justify-end text-right" data-testid="toolchain-status">
              {#if row.installed.state === 'NotInstalled'}
                <!-- Nothing to compare for a language that is not installed. -->
              {:else if row.latest === null}
                <span class="text-xs text-muted-foreground">could not check latest</span>
              {:else if row.warn}
                <Badge variant="warning">
                  <TriangleExclamationPoint class="size-3" />
                  Update available
                </Badge>
              {:else}
                <Badge variant="success">
                  <CircleCheck class="size-3" />
                  Up to date
                </Badge>
              {/if}
            </span>
          </li>
        {/each}
      </ul>
      <p class="border-t border-border bg-muted/30 px-6 py-2.5 text-xs text-muted-foreground">
        Installed versions come from your login shell. Latest releases come from endoflife.date,
        and for Node the newest LTS line.
      </p>
    {/if}
  </Card>
</div>
