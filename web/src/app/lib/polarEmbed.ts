import { onUnmounted, ref } from "vue";
import { PolarEmbedCheckout } from "@polar-sh/checkout/embed";

function cleanupPolarOverlay() {
  document.querySelectorAll('iframe[src*="polar.sh"]').forEach((el) => el.remove());
  document.querySelectorAll(".polar-loader-spinner").forEach((el) => {
    el.parentElement?.remove();
  });
  document.body.classList.remove("polar-no-scroll");
}

export function usePolarEmbed() {
  const embedBusy = ref(false);
  let activeEmbed: Awaited<ReturnType<typeof PolarEmbedCheckout.create>> | null = null;

  onUnmounted(() => {
    activeEmbed?.close();
    activeEmbed = null;
    cleanupPolarOverlay();
  });

  async function openPolarEmbed(url?: string) {
    if (!url) return;
    if (window.location.protocol !== "https:") {
      window.open(url, "_blank", "noopener");
      return;
    }
    embedBusy.value = true;
    try {
      activeEmbed?.close();
      cleanupPolarOverlay();

      const embed = await Promise.race([
        PolarEmbedCheckout.create(url, { theme: "light" }),
        new Promise<never>((_, reject) =>
          setTimeout(() => reject(new Error("POLAR_EMBED_TIMEOUT")), 3500)
        ),
      ]);

      activeEmbed = embed;
      embed.addEventListener("success", () => {
        embed.close();
        activeEmbed = null;
      });
      embed.addEventListener("close", () => {
        activeEmbed = null;
      });
    } catch {
      cleanupPolarOverlay();
      window.open(url, "_blank", "noopener");
    } finally {
      embedBusy.value = false;
    }
  }

  return { embedBusy, openPolarEmbed };
}
