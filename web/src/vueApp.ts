import type { App } from "vue";
import { router } from "./app/router";

export default function setupVueApp(app: App) {
  app.use(router);
}
