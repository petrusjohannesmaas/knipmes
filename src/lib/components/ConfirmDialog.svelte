<script lang="ts">
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';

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

<div class="fixed inset-0 z-50 grid place-items-center bg-black/50 p-4 backdrop-blur-sm">
  <Card
    class="w-full max-w-md p-5 shadow-2xl"
    role="dialog"
    aria-modal="true"
    aria-describedby="confirm-message"
    data-testid="confirm-dialog"
  >
    <p class="text-sm leading-relaxed" id="confirm-message" data-testid="confirm-message">
      {message}
    </p>
    <div class="mt-5 flex justify-end gap-2">
      <Button variant="outline" data-testid="cancel-button" onclick={oncancel}>Cancel</Button>
      <Button variant="destructive" data-testid="confirm-button" onclick={onconfirm}>
        {confirmLabel}
      </Button>
    </div>
  </Card>
</div>
