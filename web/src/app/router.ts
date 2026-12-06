import { createMemoryHistory, createRouter, createWebHistory } from "vue-router";
import LoginView from "./views/LoginView.vue";
import DashboardView from "./views/DashboardView.vue";

export const router = createRouter({
  history: import.meta.env.SSR ? createMemoryHistory() : createWebHistory(),
  routes: [
    { path: "/login", component: LoginView },
    { path: "/login/", component: LoginView },
    { path: "/dashboard", component: DashboardView },
    { path: "/dashboard/:pathMatch(.*)*", component: DashboardView },
  ],
});
