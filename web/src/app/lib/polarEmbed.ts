import { onUnmounted, ref } from "vue";
import { PolarEmbedCheckout } from "@polar-sh/checkout/embed";

export function usePolarEmbed() {
  const embedBusy = ref(false);
  let activeEmbed: Awaited<ReturnType<typeof PolarEmbedCheckout.create>> | null = null;

  onUnmounted(() => {
    activeEmbed?.close();
    activeEmbed = null;
  });

  async function openPolarEmbed(url?: string) {
    if (!url) return;
    embedBusy.value = true;
    try {
      activeEmbed?.close();
      const embed = await PolarEmbedCheckout.create(url, { theme: "light" });
      activeEmbed = embed;
      embed.addEventListener("success", () => {
        embed.close();
        activeEmbed = null;
      });
      embed.addEventListener("close", () => {
        activeEmbed = null;
      });
    } catch {
      window.open(url, "_blank", "noopener");
    } finally {
      embedBusy.value = false;
    }
  }

  return { embedBusy, openPolarEmbed };
}
