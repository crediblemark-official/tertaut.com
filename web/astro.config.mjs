import { defineConfig } from "astro/config";
import vue from "@astrojs/vue";
import tailwind from "@astrojs/tailwind";
import { resolve } from "path";

const rootDir = import.meta.dirname;
const rustApiProxy = { target: "http://localhost:3000", changeOrigin: true };

export default defineConfig({
  srcDir: "./src",
  publicDir: "./public",
  outDir: "../dist",
  output: "static",
  build: {
    format: "directory",
  },
  integrations: [
    vue({ appEntrypoint: "/src/vueApp" }),
    tailwind({
      configFile: resolve(rootDir, "./tailwind.config.mjs"),
      applyBaseStyles: false,
    }),
  ],
  server: {
    port: 4321,
  },
  vite: {
    resolve: {
      alias: {
        "@": resolve(rootDir, "./src/app"),
      },
    },
    server: {
      proxy: {
        "/api": rustApiProxy,
        "/v1": rustApiProxy,
        "/proxy": rustApiProxy,
        "/health": rustApiProxy,
      },
    },
  },
});
