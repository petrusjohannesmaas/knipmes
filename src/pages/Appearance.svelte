<script lang="ts">
  import { onDestroy, type Component } from 'svelte';
  import {
    Check,
    Copy,
    FileUp,
    Monitor,
    Moon,
    RotateCw,
    Sun,
    Trash,
    Upload,
  } from '@lucide/svelte';
  import { copyText } from '$lib/clipboard';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import ThemePreview from '$lib/components/ThemePreview.svelte';
  import Alert from '$lib/components/ui/Alert.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import CardContent from '$lib/components/ui/CardContent.svelte';
  import CardHeader from '$lib/components/ui/CardHeader.svelte';
  import { appearance } from '$lib/theme/appearance.svelte';
  import { DEFAULT_THEME_ID } from '$lib/theme/builtin';
  import { EXAMPLE_THEME, THEME_AGENT_PROMPT } from '$lib/theme/toml';
  import type { AppTheme, AppearanceMode } from '$lib/theme/types';

  const modes: { id: AppearanceMode; label: string; hint: string; icon: Component }[] = [
    { id: 'light', label: 'Light', hint: 'Always light', icon: Sun },
    { id: 'dark', label: 'Dark', hint: 'Always dark', icon: Moon },
    { id: 'system', label: 'System', hint: 'Follow the desktop', icon: Monitor },
  ];

  let fileInput = $state<HTMLInputElement | null>(null);
  let busy = $state(false);
  let message = $state('');
  let showExample = $state(false);
  let copied = $state(false);
  let copyError = $state('');
  let copyTimer: ReturnType<typeof setTimeout> | undefined;

  onDestroy(() => clearTimeout(copyTimer));

  async function copyPrompt(): Promise<void> {
    copyError = '';
    const ok = await copyText(THEME_AGENT_PROMPT);
    if (!ok) {
      copyError = 'The clipboard did not accept the text. Open the example and copy it by hand.';
      return;
    }

    copied = true;
    clearTimeout(copyTimer);
    copyTimer = setTimeout(() => (copied = false), 2_000);
  }

  async function upload(event: Event): Promise<void> {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    busy = true;
    message = '';
    appearance.clearError();
    try {
      if (file.size > 64_000) throw new Error('The theme file is larger than 64 KB.');
      const source = await file.text();
      const theme = await appearance.importTheme(source);
      message = `"${theme.name}" is now the active theme.`;
    } catch (problem) {
      if (!appearance.error) {
        appearance.error = problem instanceof Error ? problem.message : String(problem);
      }
    } finally {
      input.value = '';
      busy = false;
    }
  }

  async function remove(theme: AppTheme): Promise<void> {
    message = '';
    appearance.clearError();
    await appearance.removeTheme(theme.id);
    if (appearance.themeId === DEFAULT_THEME_ID) {
      message = `"${theme.name}" was removed. The default theme is active.`;
    }
  }
</script>

<div class="flex flex-col gap-6">
  <PageHeader
    title="Appearance"
    description="Choose a colour mode, use a built-in palette, or upload a theme file."
  >
    {#snippet actions()}
      <Button
        variant="outline"
        data-testid="theme-reset"
        disabled={appearance.themeId === DEFAULT_THEME_ID}
        onclick={() => appearance.setTheme(DEFAULT_THEME_ID)}
      >
        <RotateCw />
        Reset to Knipmes
      </Button>
    {/snippet}
  </PageHeader>

  <Card>
    <CardHeader
      title="Colour mode"
      description="Follow the desktop, or keep this window light or dark."
    />
    <CardContent class="pt-0">
      <div class="grid gap-2 sm:grid-cols-3" role="group" aria-label="Colour mode">
        {#each modes as mode (mode.id)}
          {@const Icon = mode.icon}
          <Button
            variant={appearance.mode === mode.id ? 'default' : 'outline'}
            class="h-auto justify-start px-3 py-2.5"
            aria-pressed={appearance.mode === mode.id}
            data-testid={`appearance-mode-${mode.id}`}
            onclick={() => appearance.setMode(mode.id)}
          >
            <Icon class="size-4" />
            <span class="flex flex-col items-start">
              <span class="text-sm font-medium">{mode.label}</span>
              <span
                class={appearance.mode === mode.id
                  ? 'text-xs text-primary-foreground/75'
                  : 'text-xs text-muted-foreground'}
              >
                {mode.hint}
              </span>
            </span>
          </Button>
        {/each}
      </div>
    </CardContent>
  </Card>

  <section class="space-y-3" aria-labelledby="themes-heading">
    <div class="flex items-center justify-between gap-3">
      <div>
        <h2 class="text-base font-semibold tracking-tight" id="themes-heading">Themes</h2>
        <p class="text-sm text-muted-foreground">
          Built-in palettes and files you have uploaded. The active theme follows the colour mode.
        </p>
      </div>
      <Badge variant="secondary" data-testid="theme-count">{appearance.themes.length} available</Badge>
    </div>

    <div class="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
      {#each appearance.themes as theme (theme.id)}
        {@const active = theme.id === appearance.themeId}
        <div
          class="flex flex-col rounded-xl border bg-card p-3 shadow-sm transition-colors {active
            ? 'border-primary/50 ring-1 ring-primary/20'
            : 'border-border'}"
          data-testid="theme-card"
          data-theme-id={theme.id}
        >
          <ThemePreview {theme} />
          <div class="mt-3 flex min-w-0 items-start justify-between gap-2">
            <div class="min-w-0">
              <p class="truncate text-sm font-medium">{theme.name}</p>
              <p class="truncate text-xs text-muted-foreground">
                {theme.description ?? 'Uploaded theme'}
              </p>
            </div>
            {#if active}
              <Badge data-testid="theme-active"><Check class="size-3" /> Active</Badge>
            {/if}
          </div>
          <div class="mt-3 flex items-center gap-1.5">
            <Button
              variant={active ? 'secondary' : 'outline'}
              size="sm"
              class="flex-1"
              data-testid="theme-use"
              disabled={active}
              onclick={() => appearance.setTheme(theme.id)}
            >
              {active ? 'In use' : 'Use theme'}
            </Button>
            {#if !theme.builtin}
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label={`Remove ${theme.name}`}
                title={`Remove ${theme.name}`}
                data-testid="theme-delete"
                onclick={() => remove(theme)}
              >
                <Trash />
              </Button>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  </section>

  <Card>
    <CardHeader
      title="Upload a theme"
      description="Pick a .toml file with a [light] palette, a [dark] palette, or both."
    >
      {#snippet actions()}
        <Button variant="outline" size="sm" data-testid="theme-copy-prompt" onclick={copyPrompt}>
          {#if copied}
            <Check />
            Copied
          {:else}
            <Copy />
            Copy agent prompt
          {/if}
        </Button>
        <Button variant="outline" size="sm" onclick={() => (showExample = !showExample)}>
          {showExample ? 'Hide example' : 'Show example'}
        </Button>
        <Button
          size="sm"
          data-testid="theme-upload-button"
          disabled={busy}
          onclick={() => fileInput?.click()}
        >
          <Upload />
          {busy ? 'Reading file…' : 'Choose .toml file'}
        </Button>
      {/snippet}
    </CardHeader>
    <CardContent class="space-y-4 pt-0">
      <div
        class="flex flex-col items-center justify-center rounded-lg border border-dashed border-border bg-muted/30 px-6 py-10 text-center"
      >
        <div
          class="flex size-10 items-center justify-center rounded-full bg-card text-muted-foreground shadow-sm"
        >
          <FileUp class="size-5" />
        </div>
        <p class="mt-3 text-sm font-medium">Add a theme file</p>
        <p class="mt-1 max-w-md text-xs text-muted-foreground">
          The theme is saved in the app's settings and appears in the list above. TOML only, up to
          64 KB.
        </p>
        <input
          class="sr-only"
          type="file"
          accept=".toml,text/plain,application/toml"
          aria-label="Theme file"
          data-testid="theme-upload"
          bind:this={fileInput}
          onchange={upload}
        />
      </div>

      {#if showExample}
        <div class="rounded-lg border border-border bg-muted/30 p-3">
          <p class="mb-2 text-xs font-medium text-muted-foreground">An example theme file</p>
          <pre
            class="overflow-x-auto font-mono text-xs leading-relaxed text-foreground"><code>{EXAMPLE_THEME}</code></pre>
        </div>
      {/if}

      {#if copyError}
        <Alert variant="error" data-testid="theme-copy-error">{copyError}</Alert>
      {/if}
      {#if appearance.error}
        <Alert variant="error" data-testid="theme-error">{appearance.error}</Alert>
      {/if}
      {#if message}
        <Alert variant="success" data-testid="theme-message">{message}</Alert>
      {/if}
    </CardContent>
  </Card>
</div>
