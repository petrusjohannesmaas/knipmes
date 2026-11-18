<script lang="ts">
  let {
    message,
    confirmLabel,
    onconfirm,
    oncancel,
  }: {
    message: string;
    confirmLabel: string;
    onconfirm: () => void;
    oncancel: () => void;
  } = $props();
</script>

<div class="fixed inset-0 flex items-center justify-center bg-black/40">
  <div
    class="w-96 rounded-lg border border-border bg-background p-4 shadow-lg"
    role="dialog"
    aria-modal="true"
    data-testid="confirm-dialog"
  >
    <p class="mb-4 text-sm" data-testid="confirm-message">{message}</p>
    <div class="flex justify-end gap-2">
      <button
        class="rounded-md border border-border px-3 py-2 text-sm"
        type="button"
        data-testid="cancel-button"
        onclick={oncancel}
      >
        Cancel
      </button>
      <button
        class="rounded-md bg-accent px-3 py-2 text-sm text-accent-foreground"
        type="button"
        data-testid="confirm-button"
        onclick={onconfirm}
      >
        {confirmLabel}
      </button>
    </div>
  </div>
</div>
