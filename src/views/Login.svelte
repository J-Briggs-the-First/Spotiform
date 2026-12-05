<script lang="ts">
  // Login is wired up in step 2 (PKCE + OS keychain). See docs/2026_12_05-Initial_Plan.md.
  import logo from "../assets/logo.svg";
  import { Button } from "$lib/components/ui/button/index.js";
</script>

<section class="flex max-w-md flex-col items-center gap-4 text-center">
  <img src={logo} alt="" class="size-24" />
  <h1 class="text-3xl font-semibold tracking-tight">Spotiform</h1>
  <p class="text-muted-foreground">
    Manage your Spotify playlists and build new ones from your tastes.
  </p>
  <Button size="lg" disabled>Log in with Spotify (coming soon)</Button>
</section>
