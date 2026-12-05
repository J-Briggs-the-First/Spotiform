<script lang="ts">
  import { mode, toggleMode } from "mode-watcher";
  import MoonIcon from "@lucide/svelte/icons/moon";
  import SunIcon from "@lucide/svelte/icons/sun";
  import { Button } from "$lib/components/ui/button/index.js";

  const isDark = $derived(mode.current === "dark");
</script>

<Button
  variant="ghost"
  size="icon"
  onclick={toggleMode}
  aria-label={isDark ? "Switch to light theme" : "Switch to dark theme"}
  title={isDark ? "Light theme" : "Dark theme"}
>
  {#if isDark}
    <SunIcon />
  {:else}
    <MoonIcon />
  {/if}
</Button>
