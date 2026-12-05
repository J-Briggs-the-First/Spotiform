<script lang="ts">
  import { ModeWatcher } from "mode-watcher";
  import ThemeToggle from "$lib/components/ThemeToggle.svelte";
  import Login from "./views/Login.svelte";
</script>

<!-- Dark by default; the user's choice is remembered locally. -->
<ModeWatcher defaultMode="dark" disableHeadScriptInjection disableTransitions={false} />

<div class="flex min-h-screen flex-col">
  <header class="flex justify-end p-3">
    <ThemeToggle />
  </header>
  <main class="grid flex-1 place-items-center p-4">
    <Login />
  </main>
</div>
