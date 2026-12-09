import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { authClient } from "../lib/auth";
import { PLAN_LABEL_MAP } from "../lib/dashboardNav";
import {
  buildDashboardCmdItems,
  buildGlobalNavItems,
  handleDashboardKeydown,
} from "../lib/dashboardCmdPalette";
import { createDashboardRefs } from "../lib/dashboardRefs";
import { useDashboardActions } from "./useDashboardActions";
import { useDashboardRouting } from "./useDashboardRouting";
import { useToast } from "./useToast";

export function useDashboardState() {
  const route = useRoute();
  const router = useRouter();
  const session = authClient.useSession();
  const { show: showToast } = useToast();
  const r = createDashboardRefs();

  const showAdvancedMode = ref(
    typeof window !== "undefined" && window.localStorage.getItem("tertaut_advanced_mode") === "1"
  );
  function toggleAdvancedMode() {
    showAdvancedMode.value = !showAdvancedMode.value;
    if (typeof window !== "undefined") {
      window.localStorage.setItem("tertaut_advanced_mode", showAdvancedMode.value ? "1" : "0");
    }
  }

  const globalNavItems = computed(() => buildGlobalNavItems(r.licenses.value.length));
  const currentPlanLabel = computed(
    () => PLAN_LABEL_MAP[String(r.accountPlan.value?.planTier || "free")] || "Free ($0)"
  );
  const currentActivations = computed(() =>
    Number(r.accountPlan.value?.usage?.activeActivations ?? 0)
  );
  const currentMaxActivations = computed(
    () => r.accountPlan.value?.usage?.maxActiveActivations ?? null
  );
  const selectedProduct = computed(
    () => r.products.value.find((p) => p.id === r.selectedProductId.value) || null
  );
  const productLicenses = computed(() => {
    const envMode = selectedProduct.value?.mode === "test" ? "test" : "live";
    return r.licenses.value.filter(
      (l) => l.appId === r.selectedProductId.value && (l.mode || "live") === envMode
    );
  });
  const activeConnectorsCount = computed(() => r.connectors.value.filter((c) => c.enabled).length);

  let fetchContextFn: (pid: string) => Promise<void> = async () => {};
  const routing = useDashboardRouting(route, router, r, (pid) => fetchContextFn(pid));
  const actions = useDashboardActions(
    route,
    { ...r, selectedProduct },
    showToast,
    routing.openWorkspace
  );
  fetchContextFn = actions.fetchProductContextData;

  const cmdItems = computed(() =>
    buildDashboardCmdItems(
      r.products.value,
      r.cmdQuery.value,
      routing.openWorkspace,
      routing.switchGlobal
    )
  );
  watch(cmdItems, () => {
    r.cmdActiveIdx.value = 0;
  });

  const handleKeydown = (e: KeyboardEvent) => handleDashboardKeydown(e, r, cmdItems.value);

  onMounted(() => {
    try {
      r.sidebarCollapsed.value = localStorage.getItem("tertaut_sidebar_collapsed") === "1";
    } catch {}
    actions.loadOverview();
    window.addEventListener("keydown", handleKeydown);
  });
  onBeforeUnmount(() => window.removeEventListener("keydown", handleKeydown));

  return {
    session,
    ...r,
    globalNavItems,
    currentPlanLabel,
    currentActivations,
    currentMaxActivations,
    selectedProduct,
    productLicenses,
    activeConnectorsCount,
    cmdItems,
    showAdvancedMode,
    toggleAdvancedMode,
    showToast,
    ...routing,
    ...actions,
  };
}
