<script lang="ts">
  import { Input, Button } from '$lib/components/ui';
  import { FolderOpen, File as FileIcon } from 'lucide-svelte';
  import { pickFolder, pickFile } from '$lib/tauri/api';

  let { value = $bindable(''), placeholder = '', kind = 'folder', id }:
    { value?: string; placeholder?: string; kind?: 'folder' | 'file'; id?: string } = $props();

  async function browse() {
    const picked = kind === 'folder' ? await pickFolder() : await pickFile();
    if (picked) value = picked;
  }
</script>
<div class="flex gap-2">
  <Input {id} bind:value {placeholder} spellcheck={false} />
  <Button variant="outline" size="icon" onclick={browse} title="Browse">
    {#if kind === 'folder'}<FolderOpen class="h-4 w-4" />{:else}<FileIcon class="h-4 w-4" />{/if}
  </Button>
</div>
