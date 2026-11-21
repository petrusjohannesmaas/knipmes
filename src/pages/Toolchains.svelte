<script lang="ts">
  import { CircleCheck, TriangleExclamationPoint } from '@lucide/svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Alert from '$lib/components/ui/Alert.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import CardContent from '$lib/components/ui/CardContent.svelte';
  import CardHeader from '$lib/components/ui/CardHeader.svelte';
  import EmptyState from '$lib/components/ui/EmptyState.svelte';
  import Table from '$lib/components/ui/Table.svelte';
  import TableBody from '$lib/components/ui/TableBody.svelte';
  import TableCell from '$lib/components/ui/TableCell.svelte';
  import TableHead from '$lib/components/ui/TableHead.svelte';
  import TableHeader from '$lib/components/ui/TableHeader.svelte';
  import TableRow from '$lib/components/ui/TableRow.svelte';
  import { toolchains, type Installed, type Toolchain } from '$lib/api';

  let rows = $state<Toolchain[]>([]);
  let error = $state('');
  let loading = $state(true);

  const warnCount = $derived(rows.filter((row) => row.warn).length);

  function installedText(installed: Installed): string {
    return installed.state === 'Version' ? installed.version : 'Not installed';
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
    <CardHeader
      title="Languages"
      description="Versions are read from this machine and compared with the latest release."
    />
    <CardContent class="p-0 pt-0">
      {#if loading}
        <EmptyState title="Checking toolchains" description="Reading the installed versions." />
      {:else if rows.length === 0}
        <EmptyState
          title="No toolchains found"
          description="Node, Rust, Python and Go were not found on this machine."
        />
      {:else}
        <Table>
          <TableHeader class="bg-muted/40">
            <TableRow>
              <TableHead>Language</TableHead>
              <TableHead>Installed</TableHead>
              <TableHead>Latest</TableHead>
              <TableHead>Status</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {#each rows as row (row.name)}
              <TableRow data-testid="toolchain-row">
                <TableCell class="whitespace-nowrap font-mono font-medium" data-testid="toolchain-name">
                  {row.name}
                </TableCell>
                <TableCell class="whitespace-nowrap font-mono tabular-nums" data-testid="toolchain-installed">
                  {installedText(row.installed)}
                </TableCell>
                <TableCell
                  class="whitespace-nowrap font-mono tabular-nums text-muted-foreground"
                  data-testid="toolchain-latest"
                >
                  {row.latest ?? 'unknown'}
                </TableCell>
                <TableCell class="whitespace-nowrap" data-testid="toolchain-status">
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
                </TableCell>
              </TableRow>
            {/each}
          </TableBody>
        </Table>
      {/if}
    </CardContent>
  </Card>
</div>
