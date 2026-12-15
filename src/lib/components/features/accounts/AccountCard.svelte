<script lang="ts">
  /**
   * @component CredentialCard
   * @description Main credential card container.
   */
  import { _ } from "svelte-i18n";
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import { type Account } from "$lib/stores/stores.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { onDestroy } from "svelte";

  import CredentialHeader from "./CredentialHeader.svelte";
  import CredentialField from "./CredentialField.svelte";
  import Capsule from "$lib/components/core/primitives/Capsule.svelte";

  //Props
  let {
    account,
    locale,
    ondelete,
    onrefresh,
  }: {
    account: Account;
    locale: string;
    ondelete: (id: string) => void;
    onrefresh?: () => void;
  } = $props();

  // REACTIVE STATES
  let revealed = $state(false);
  let decryptedPassword: string | null = $state(null);
  let decryptedRecoveryCode: string | null = $state(null);
  let decryptedNotes: string | null = $state(null);
  let copyTimer: number | null = $state(null);
  let recoveryCopyTimer: number | null = $state(null);
  let userCopyTimer: number | null = $state(null);

  type CopyTimerId = "pass" | "user" | "recovery";
  let copyIntervals: Partial<Record<CopyTimerId, ReturnType<typeof setInterval>>> = {};
  let lastCopied: CopyTimerId | null = null;

  // ASSISTANTS AND FORMATORS
  /**
   * Format the credential addition date according to the selected language
   */
  function formatDate(iso: string): string {
    try {
      return new Date(iso).toLocaleDateString(
        locale === "es" ? "es-ES" : "en-US",
        {
          day: "2-digit",
          month: "short",
          year: "numeric",
        },
      );
    } catch {
      return iso;
    }
  }

  // COPY AND CLIPBOARD (SECURITY)
  /**
   * Writes the text safely to the platform's native clipboard
   */
  async function copyToClipboard(
    text: string,
    timerId: "pass" | "user" | "recovery",
  ): Promise<void> {
    try {
      await writeText(text);
    } catch (e) {
      console.warn("Tauri clipboard write failed:", e);
      return;
    }
    startCountdown(timerId);
  }

  /**
   * Decrypts the password in the Rust backend and copies it securely
   */
  async function copyPassword() {
    try {
      const plain = await invoke<string>("decrypt_secret", {
        ciphertext: account.password_cipher,
      });
      await copyToClipboard(plain, "pass");
    } catch (e) {
      console.error("Failed to decrypt for copy", e);
    }
  }

  /**
   * Decrypts the recovery code in the Rust backend and copies it securely
   */
  async function copyRecoveryCode() {
    if (!account.recovery_code_cipher) return;
    try {
      const plain = await invoke<string>("decrypt_secret", {
        ciphertext: account.recovery_code_cipher,
      });
      await copyToClipboard(plain, "recovery");
    } catch (e) {
      console.error("Failed to decrypt for copy", e);
    }
  }

  /**
   * Toggles the on-screen display of encrypted fields (password, codes, notes)
   */
  async function toggleReveal() {
    if (revealed) {
      revealed = false;
      decryptedPassword = null;
      decryptedRecoveryCode = null;
      decryptedNotes = null;
    } else {
      try {
        decryptedPassword = await invoke<string>("decrypt_secret", {
          ciphertext: account.password_cipher,
        });
        if (account.recovery_code_cipher) {
          decryptedRecoveryCode = await invoke<string>("decrypt_secret", {
            ciphertext: account.recovery_code_cipher,
          });
        }
        if (account.notes_cipher) {
          decryptedNotes = await invoke<string>("decrypt_secret", {
            ciphertext: account.notes_cipher,
          });
        }
        revealed = true;
      } catch (e) {
        console.error("Failed to decrypt", e);
      }
    }
  }

  /**
   * Starts the 30-second security countdown after copying a sensitive field
   */
  function startCountdown(timerId: CopyTimerId): void {
    const SECONDS = 30;
    const existing = copyIntervals[timerId];
    if (existing) {
      clearInterval(existing);
    }

    const setTimer = (value: number | null) => {
      if (timerId === "pass") copyTimer = value;
      else if (timerId === "recovery") recoveryCopyTimer = value;
      else userCopyTimer = value;
    };

    const getTimer = () => {
      if (timerId === "pass") return copyTimer;
      if (timerId === "recovery") return recoveryCopyTimer;
      return userCopyTimer;
    };

    lastCopied = timerId;
    setTimer(SECONDS);

    copyIntervals[timerId] = setInterval(() => {
      const current = getTimer();
      if (current === null || current <= 1) {
        const interval = copyIntervals[timerId];
        if (interval) clearInterval(interval);
        delete copyIntervals[timerId];
        setTimer(null);
        // Only clear the clipboard if this field was the last copied value.
        if (lastCopied === timerId) {
          lastCopied = null;
          writeText("").catch(() => {});
        }
      } else {
        setTimer(current - 1);
      }
    }, 1000);
  }

  onDestroy(() => {
    for (const timerId of Object.keys(copyIntervals) as CopyTimerId[]) {
      const interval = copyIntervals[timerId];
      if (interval) clearInterval(interval);
    }
    copyIntervals = {};
  });
</script>

<!-- RENDERING OF THE CREDENTIAL CARD -->
<Capsule
  class="border-surface/8 hover:border-accent/30"
  data-card-id={account.id}
>
  {#snippet header(expanded)}
    <!-- Decoupled Modular Header -->
    <CredentialHeader
      {account}
      {expanded}
      ondelete={() => ondelete(account.id)}
      {onrefresh}
    />
  {/snippet}

  <!-- Password Field -->
  <CredentialField
    label={$_("accounts.password_label")}
    value={decryptedPassword || ""}
    isSecret={true}
    {revealed}
    countdown={copyTimer}
    oncopy={copyPassword}
    ontogglereveal={toggleReveal}
  />

  <!-- Recovery Code Field (Optional) -->
  {#if account.recovery_code_cipher}
    <CredentialField
      label={$_("accounts.recovery_code_label")}
      value={decryptedRecoveryCode || ""}
      isSecret={true}
      {revealed}
      showRevealButton={false}
      placeholder="••••••••••••"
      countdown={recoveryCopyTimer}
      oncopy={copyRecoveryCode}
    />
  {/if}

  <!-- Username / Email Field -->
  <CredentialField
    label={$_("accounts.username_label")}
    value={account.username}
    countdown={userCopyTimer}
    oncopy={() => copyToClipboard(account.username, "user")}
  />

  <!-- Additional Notes (Optional) -->
  {#if account.notes_cipher}
    {#if decryptedNotes}
      <div
        class="text-xs text-text-muted p-2 px-2 bg-panel/15 rounded-sm border-l-2 border-accent-dim whitespace-pre-wrap max-h-15 overflow-auto"
      >
        {decryptedNotes}
      </div>
    {:else}
      <div class="text-xs text-text-muted/40 italic px-2">
        {$_("documents.notes_locked")}
      </div>
    {/if}
  {/if}

  <!-- Creation Date -->
  <div class="text-xs text-text-muted text-right">
    {$_("accounts.added_at", {
      values: { date: formatDate(account.created_at) },
    })}
  </div>
</Capsule>
