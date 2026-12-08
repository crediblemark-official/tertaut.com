import { fileURLToPath } from "url";
import { dirname, resolve } from "path";

const __dirname = dirname(fileURLToPath(import.meta.url));

/** @type {import('tailwindcss').Config} */
export default {
  content: [resolve(__dirname, "src/**/*.{astro,vue,ts,tsx}")],
  theme: {
    extend: {
      fontFamily: {
        sans: ['"Plus Jakarta Sans"', "system-ui", "-apple-system", "sans-serif"],
        mono: ['"JetBrains Mono"', "ui-monospace", "SFMono-Regular", "monospace"],
      },
      colors: {
        canvas: "var(--wa-canvas)",
        "canvas-app": "var(--wa-canvas-app)",
        surface: "var(--wa-surface)",
        "surface-raised": "var(--wa-surface-raised)",
        ink: "var(--wa-ink)",
        brand: {
          DEFAULT: "var(--wa-brand)",
          hover: "var(--wa-brand-hover)",
          accent: "var(--wa-brand-accent)",
          light: "var(--wa-brand-light)",
        },
        border: {
          subtle: "var(--wa-border)",
          strong: "var(--wa-border-strong)",
        },
      },
      borderRadius: {
        xl: "8px",
        "2xl": "8px",
        "3xl": "8px",
      },
    },
  },
  plugins: [],
};
