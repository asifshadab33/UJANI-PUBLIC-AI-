import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { subscribeWithCleanup } from "./asyncEventSubscription.js";
import { invoke } from "@tauri-apps/api/core";
import UpdateNotice from "./UpdateNotice";
import LocalFinder from "./LocalFinder";
import ChatMessageContent from "./ChatMessageContent";
import EverydayTools from "./EverydayTools";
import EverydayWritingActions from "./EverydayWritingActions";
import IntegrationDirectory from "./IntegrationDirectory";
import SecurityCentre from "./SecurityCentre";
import FeaturePermissionsCentre from "./FeaturePermissionsCentre";
import ReminderCentre from "./ReminderCentre";
import ModelCatalogue from "./ModelCatalogue";
import { evidenceSummary, capabilityStatusLabel, booleanCapabilityLabel, formatOptionalNumber, formatOptionalBytes } from "./modelInventoryV2Presentation.js";
import { MODEL_SELECTION_STORAGE_KEY, readModelSelectionPreference } from "./modelSelectionPreference.js";
import { dismissFirstRunGuide, reopenFirstRunGuide as reopenFirstRunGuidePreference, shouldShowFirstRunGuide } from "./firstRunGuidePreference.js";
import { Activity, Cpu, HardDrive, ShieldCheck, Sparkles, Zap, LockKeyhole, Send, Monitor, CheckCircle2, CircleHelp, BrainCircuit, ExternalLink, ListChecks } from "lucide-react";

type TaskProgressEvent = { task_id: string; stage: string; message: string; progress_percent: number };
type ChatDeltaEvent = { task_id: string; delta: string };
type DeviceInfo = { os: string; architecture: string; logical_cpus: number; total_memory_mb: number; available_memory_mb: number; system_locale: string };
type CapabilityRecord = { id: string; category: string; state: "available" | "unavailable" | "unknown"; source: string; detail: string };
type OperationDescriptor = { id: string; description: string; required_capabilities: string[]; minimum_available_memory_mb: number };
type CapabilitySnapshot = { capabilities: CapabilityRecord[]; operations: OperationDescriptor[]; available_memory_mb: number };
type ToolManifest = { id: string; version: string; name: string; description: string; category: string; execution: string; network: string; permissions: string[]; budget: { max_input_bytes: number; max_output_bytes: number; max_memory_mb: number; max_runtime_ms: number }; adapter_available: boolean };
type WorkflowNode = { id: string; operation_id: string; depends_on: string[] };
type WorkflowPlan = { accepted: boolean; schema_version: number; ordered_node_ids: string[]; required_capabilities: string[]; estimated_peak_memory_mb: number; available_memory_mb: number; reason: string; execution_started: boolean };
type ModelRecommendation = { recommended_model: string | null; available_memory_mb: number; usable_memory_budget_mb: number; candidates: { name: string; size_bytes: number; estimated_working_memory_mb: number | null; estimated_to_fit: boolean; reason: string }[]; explanation: string };
type WorkflowExecution = { plan: WorkflowPlan; result: DocumentPipelineResult };
type TaskPlan = { operation_id: string; accepted: boolean; execution_location: string; required_capabilities: string[]; missing_capabilities: string[]; minimum_available_memory_mb: number; available_memory_mb: number; reason: string; execution_started: boolean };
type RunResult = { operation: string; output: string; execution: string };
type ModelInfo = { id: string; name: string; provider: string; available: boolean; is_mock: boolean; required_capabilities: string[]; status: string };
type InferenceResult = { model_id: string; model_name: string; output: string; execution: string; is_mock: boolean };
type RouteDecision = { mode: string; action: string; allowed: boolean; external_data_transfer_permitted: boolean; collaboration_rounds: number; reason: string; enforcement_boundary_required: boolean };
type InventoryEvidence = { source: string; confidence: string; observed_at_unix_ms: number | null };
type InventoryV2Capability = { name: string; status: "supported" | "unsupported" | "unknown"; evidence: InventoryEvidence };
type InventoryV2Model = {
  model_ref: string; runtime_id: string; display_name: string; family: string | null; version: string | null;
  availability: string; size_bytes: number | null; capabilities: InventoryV2Capability[];
  context: { max_tokens: number | null; evidence: InventoryEvidence };
  tool_use: { supported: boolean | null; evidence: InventoryEvidence };
  vision: { supported: boolean | null; max_image_bytes: number | null; supported_mime_types: string[]; evidence: InventoryEvidence };
  embeddings: { supported: boolean | null; dimensions: number | null; evidence: InventoryEvidence };
  resource_estimates: { minimum_memory_mb: number | null; minimum_accelerator_memory_mb: number | null; minimum_storage_bytes: number | null; recommended_cpu_threads: number | null; evidence: InventoryEvidence };
  compatibility: { status: "compatible" | "incompatible" | "unknown"; supported_os: string[]; supported_architectures: string[]; required_accelerator_kinds: string[]; required_accelerator_apis: string[]; evidence: InventoryEvidence };
  evidence: InventoryEvidence;
};
type ModelRuntimeInventoryV2 = { schema_version: number; generated_at_unix_ms: number; models: InventoryV2Model[] };
type InventoryModel = { model_ref: string; display_name: string; family: string | null; version: string | null; context_length_tokens: number | null; capabilities: string[]; evidence: InventoryEvidence };
type ModelRuntimeInventory = {
  schema_version: number;
  generated_at_unix_ms: number;
  platform: { os: string; os_version: string | null; architecture: string };
  hardware: {
    cpu_logical_cores: number | null;
    memory_total_mb: number | null;
    memory_available_mb: number | null;
    storage_free_mb: number | null;
    accelerators: { kind: string; vendor: string | null; device_family: string | null; memory_mb: number | null; runtime_api: string | null; evidence: InventoryEvidence }[];
  };
  runtimes: { runtime_id: string; provider: string; version: string | null; availability: string; network_scope: string; evidence: InventoryEvidence }[];
  models: InventoryModel[];
  privacy: { contains_prompts: boolean; contains_user_files: boolean; contains_local_paths: boolean; contains_credentials: boolean };
};
type OllamaStatus = { available: boolean; models: { name: string; size: number }[]; inventory: ModelRuntimeInventory; inventory_v2?: ModelRuntimeInventoryV2 | null; recommendation: ModelRecommendation };
type AiTaskResult = { mode_used: string; execution_location: string; model: string; output: string };
type DocumentPipelineResult = { analysis: FileAnalysis; summary: string; translated_summary: string | null; translation_language: string | null; source_text_bytes: number; chunks_processed: number; total_chunks: number; execution_location: string; model: string };
type FileAnalysis = { file_name: string; file_type: string; size_bytes: number; content_preview: string; word_count: number; line_count: number; top_keywords: string[] };
type ImageInfo = { file_name: string; format: string; size_bytes: number; dimensions: [number, number] | null; description: string };
type HistoryEntry = { id: number; prompt: string; output: string; mode: string; model: string; kind: string; created_at: number };
type HistorySettings = { enabled: boolean; retention_days: number; max_entries: number };
type NetworkActivity = { observation: "measured" | "inferred" | "unknown"; destinations: string[]; bytes_sent: number | null; bytes_received: number | null };
type ExecutionReceipt = { schema_version: number; task_id: string; operation_id: string; location: string; adapter_id: string; adapter_version: string; model_id: string | null; model_version: string | null; input_sha256: string; output_sha256: string; started_at_unix_ms: number; completed_at_unix_ms: number; user_approval_id: string | null; network_activity?: NetworkActivity };
type ReceiptLedgerStatus = { entries: number; valid: boolean; head_sha256: string };
type CloudBudgetStatus = { utc_day: number; reserved_tokens: number; daily_limit_tokens: number; remaining_tokens: number };
type ReceiptLedgerEntry = { receipt: ExecutionReceipt; record_hash: string };
type ChatMessage = { role: "user" | "assistant"; content: string };
function composeConversationPrompt(messages: ChatMessage[], current: string): string {
  const currentText = current.trim();
  const context = messages.slice(-8).map((message) => `${message.role === "user" ? "User" : "Assistant"}: ${message.content.slice(0, 2400)}`).join("\n\n");
  const contextBudget = Math.max(0, 14000 - currentText.length - 40);
  const clippedContext = contextBudget > 0 ? context.slice(-contextBudget) : "";
  return clippedContext ? `Conversation context (recent messages):\n${clippedContext}\n\nUser: ${currentText}\nAssistant:` : currentText;
}
type FolderFileResult = { file_name: string; size_bytes: number; word_count: number; line_count: number; top_keywords: string[]; summary: string | null; note: string };
type FolderImportResult = { cancelled: boolean; files: FolderFileResult[]; total_bytes: number; skipped_file_count: number; skipped_file_names: string[] };
const CLOUD_PROVIDER_PRESETS = [
  { id: "openai", label: "OpenAI", endpoint: "https://api.openai.com/v1/chat/completions", model: "gpt-4o-mini" },
  { id: "openrouter", label: "OpenRouter (check for free models)", endpoint: "https://openrouter.ai/api/v1/chat/completions", model: "" },
  { id: "groq", label: "Groq (check current free limits)", endpoint: "https://api.groq.com/openai/v1/chat/completions", model: "" },
  { id: "together", label: "Together AI", endpoint: "https://api.together.xyz/v1/chat/completions", model: "" },
  { id: "custom", label: "Custom OpenAI-compatible API", endpoint: "", model: "" }
] as const;
const isTauri = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
type ModelSelectionMode = "auto" | "manual";

/// Read a selected file using the browser's native encoder rather than expanding
/// binary bytes into millions of JSON numbers for Tauri IPC.
function readFileAsBase64(file: File, signal?: AbortSignal, onReadComplete?: () => void): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    const cleanup = () => signal?.removeEventListener("abort", abort);
    const abort = () => reader.abort();
    if (signal?.aborted) {
      reject(new Error("PDF upload cancelled by user."));
      return;
    }
    reader.onerror = () => {
      cleanup();
      reject(reader.error ?? new Error("Could not read the selected file."));
    };
    reader.onabort = () => {
      cleanup();
      reject(new Error("PDF upload cancelled by user."));
    };
    reader.onload = () => {
      cleanup();
      const result = reader.result;
      if (typeof result !== "string") {
        reject(new Error("The selected file could not be encoded."));
        return;
      }
      const separator = result.indexOf(",");
      if (separator < 0) {
        reject(new Error("The selected file could not be encoded as base64."));
        return;
      }
      onReadComplete?.();
      resolve(result.slice(separator + 1));
    };
    signal?.addEventListener("abort", abort, { once: true });
    reader.readAsDataURL(file);
  });
}

export default function App() {
  const [device, setDevice] = useState<DeviceInfo | null>(null);
  const [activeSidebarSection, setActiveSidebarSection] = useState<"new-task" | "activity" | "resources" | "security-centre" | "features" | "integrations" | "help-support">("new-task");
  const [showFirstRunGuide, setShowFirstRunGuide] = useState(shouldShowFirstRunGuide);
  const [deviceError, setDeviceError] = useState("");
  const [deviceBusy, setDeviceBusy] = useState(false);
  const [request, setRequest] = useState("");
  const [localChatMessages, setLocalChatMessages] = useState<ChatMessage[]>([]);
  const [localStreamingText, setLocalStreamingText] = useState("");
  const pendingChatDeltaRef = useRef("");
  const chatDeltaFrameRef = useRef<number | null>(null);
  const [cloudChatMessages, setCloudChatMessages] = useState<ChatMessage[]>([]);
  const [result, setResult] = useState<RunResult | null>(null);
  const [busy, setBusy] = useState(false);
  const [policy, setPolicy] = useState("local");
  const [history, setHistory] = useState<string[]>([]);
  const [persistentHistory, setPersistentHistory] = useState<HistoryEntry[]>([]);
  const [historySettings, setHistorySettings] = useState<HistorySettings | null>(null);
  const [historyError, setHistoryError] = useState("");
  const [historyBusy, setHistoryBusy] = useState(false);
  const [receiptLedgerStatus, setReceiptLedgerStatus] = useState<ReceiptLedgerStatus | null>(null);
  const [executionReceipts, setExecutionReceipts] = useState<ReceiptLedgerEntry[]>([]);
  const [receiptBusy, setReceiptBusy] = useState(false);
  const [receiptError, setReceiptError] = useState("");
  const [models, setModels] = useState<ModelInfo[]>([]);
  const [selectedModel, setSelectedModel] = useState("auto");
  const [modelBusy, setModelBusy] = useState(false);
  const [modelResult, setModelResult] = useState<InferenceResult | null>(null);
  const [modelError, setModelError] = useState("");
  const [executionMode, setExecutionMode] = useState("smart");
  const [externalApproved, setExternalApproved] = useState(false);
  const [routeDecision, setRouteDecision] = useState<RouteDecision | null>(null);
  const [routeBusy, setRouteBusy] = useState(false);
  const [routeError, setRouteError] = useState("");
  const [ollamaStatus, setOllamaStatus] = useState<OllamaStatus | null>(null);
  const [ollamaError, setOllamaError] = useState("");
  const [ollamaBusy, setOllamaBusy] = useState(false);
  const [initialModelSelection] = useState(readModelSelectionPreference);
  const [modelSelectionMode, setModelSelectionMode] = useState<ModelSelectionMode>(initialModelSelection.mode);
  const [ollamaModel, setOllamaModel] = useState(initialModelSelection.model);
  const [autoSelectionInitialized, setAutoSelectionInitialized] = useState(Boolean(initialModelSelection.model));
  const [modelPullName, setModelPullName] = useState("llama3.2");
  const [modelPullBusy, setModelPullBusy] = useState(false);
  const [activeModelPullTaskId, setActiveModelPullTaskId] = useState<string | null>(null);
  const [modelPullError, setModelPullError] = useState("");
  const [cloudProviderPreset, setCloudProviderPreset] = useState("openai");
  const [aiBusy, setAiBusy] = useState(false);
  const [activeTaskId, setActiveTaskId] = useState<string | null>(null);
  const [taskProgress, setTaskProgress] = useState<TaskProgressEvent | null>(null);
  const [receiptWarnings, setReceiptWarnings] = useState<TaskProgressEvent[]>([]);
  const [aiResult, setAiResult] = useState<AiTaskResult | null>(null);
  const [fileAnalysis, setFileAnalysis] = useState<FileAnalysis | null>(null);
  const [fileText, setFileText] = useState("");
  const [fileSummary, setFileSummary] = useState("");
  const [filePipelineMeta, setFilePipelineMeta] = useState("");
  const [fileTranslatedSummary, setFileTranslatedSummary] = useState("");
  const [translateSummary, setTranslateSummary] = useState(false);
  const [summaryBusy, setSummaryBusy] = useState(false);
  const [activeDocumentTaskId, setActiveDocumentTaskId] = useState<string | null>(null);
  const pdfReadControllerRef = useRef<AbortController | null>(null);
  const [imageInfo, setImageInfo] = useState<ImageInfo | null>(null);
  const [fileError, setFileError] = useState("");
  const [folderResults, setFolderResults] = useState<FolderFileResult[]>([]);
  const [folderBusy, setFolderBusy] = useState(false);
  const [activeFolderTaskId, setActiveFolderTaskId] = useState<string | null>(null);
  const [folderError, setFolderError] = useState("");
  const [folderNotice, setFolderNotice] = useState("");
  const [translationText, setTranslationText] = useState("");
  const [targetLanguage, setTargetLanguage] = useState("English");
  const [translationResult, setTranslationResult] = useState("");
  const [translationBusy, setTranslationBusy] = useState(false);
  const [activeTranslationTaskId, setActiveTranslationTaskId] = useState<string | null>(null);
  const [capabilitySnapshot, setCapabilitySnapshot] = useState<CapabilitySnapshot | null>(null);
  const [capabilityBusy, setCapabilityBusy] = useState(false);
  const [capabilityError, setCapabilityError] = useState("");
  const [toolCatalogue, setToolCatalogue] = useState<ToolManifest[] | null>(null);
  const [toolCatalogueBusy, setToolCatalogueBusy] = useState(false);
  const [toolCatalogueError, setToolCatalogueError] = useState("");
  const [plannedOperation, setPlannedOperation] = useState("local.ai.generate");
  const [taskPlan, setTaskPlan] = useState<TaskPlan | null>(null);
  const [workflowPlan, setWorkflowPlan] = useState<WorkflowPlan | null>(null);
  const [workflowBusy, setWorkflowBusy] = useState(false);
  const [activeWorkflowTaskId, setActiveWorkflowTaskId] = useState<string | null>(null);
  const [workflowExecution, setWorkflowExecution] = useState<WorkflowExecution | null>(null);
  const [modelRecommendation, setModelRecommendation] = useState<ModelRecommendation | null>(null);
  const [recommendationError, setRecommendationError] = useState("");
  const [recommendationBusy, setRecommendationBusy] = useState(false);
  const [cloudEndpoint, setCloudEndpoint] = useState("https://api.openai.com/v1/chat/completions");
  const [cloudModel, setCloudModel] = useState("gpt-4o-mini");
  const [cloudTokenParameter, setCloudTokenParameter] = useState("auto");
  const [cloudDataClassification, setCloudDataClassification] = useState("unclassified");
  const [cloudApiKey, setCloudApiKey] = useState("");
  const [cloudConsent, setCloudConsent] = useState(false);
  const [cloudConsentSnapshot, setCloudConsentSnapshot] = useState("");
  const [localCapacityFallbackNotice, setLocalCapacityFallbackNotice] = useState("");
  const cloudConversationPrompt = composeConversationPrompt(cloudChatMessages, request);
  const cloudApprovalSnapshot = JSON.stringify([cloudEndpoint.trim(), cloudModel.trim(), cloudTokenParameter, cloudConversationPrompt, executionMode, cloudDataClassification]);
  const selectedInventoryModel = ollamaStatus?.inventory.models.find((model) => model.model_ref === ollamaModel);
  const selectedInventoryModelV2 = ollamaStatus?.inventory_v2?.models.find((model) => model.model_ref === ollamaModel);
  const inventoryAvailableMemoryMb = ollamaStatus?.inventory.hardware.memory_available_mb;
  const inventoryRuntime = ollamaStatus?.inventory.runtimes.find((runtime) => runtime.runtime_id === "ollama.local");
  const fitModelCandidates = modelRecommendation?.candidates.filter((candidate) => candidate.estimated_to_fit) ?? [];
  const balancedFitModel = fitModelCandidates[Math.floor(fitModelCandidates.length / 2)] ?? null;
  const largestFitModel = fitModelCandidates[fitModelCandidates.length - 1] ?? null;

  // Persist only the user's model-selection preference; never store prompts, files or credentials.
  useEffect(() => {
    try {
      window.localStorage.setItem(MODEL_SELECTION_STORAGE_KEY, JSON.stringify({
        mode: modelSelectionMode,
        model: ollamaModel,
      }));
    } catch {
      // Persistence is best-effort; model selection remains usable for this session.
    }
  }, [modelSelectionMode, ollamaModel]);

  // Automatic mode runs only after the user selects it. Fresh installs start with no
  // selected model; the user must choose an installed model or explicitly choose Automatic.
  // Unknown capabilities are never silently treated as chat-capable.
  useEffect(() => {
    if (modelSelectionMode !== "auto" || !isTauri() || !ollamaStatus?.available || autoSelectionInitialized) return;
    const recommended = ollamaStatus.recommendation.recommended_model;
    if (recommended && ollamaStatus.models.some((model) => model.name === recommended)) {
      setOllamaModel(recommended);
      setAutoSelectionInitialized(true);
    }
  }, [modelSelectionMode, ollamaStatus, autoSelectionInitialized]);
  const [cloudBusy, setCloudBusy] = useState(false);
  const [activeCloudTaskId, setActiveCloudTaskId] = useState<string | null>(null);
  const [cloudResult, setCloudResult] = useState("");
  const [cloudError, setCloudError] = useState("");
  const [cloudBudgetStatus, setCloudBudgetStatus] = useState<CloudBudgetStatus | null>(null);
  const [cloudBudgetLimitInput, setCloudBudgetLimitInput] = useState("250000");
  const [cloudBudgetBusy, setCloudBudgetBusy] = useState(false);
  const [cloudBudgetError, setCloudBudgetError] = useState("");

  useEffect(() => {
    if (!isTauri()) return;
    let cancelled = false;
    invoke<CloudBudgetStatus>("get_cloud_budget_status")
      .then((status) => { if (!cancelled) { setCloudBudgetStatus(status); setCloudBudgetLimitInput(String(status.daily_limit_tokens)); } })
      .catch((error) => { if (!cancelled) setCloudBudgetError("Cloud budget status unavailable: " + String(error)); });
    return () => { cancelled = true; };
  }, []);

  useEffect(() => {
    // Deliberately do not invoke native services during first render. The launcher
    // must be interactive even if Ollama, the OS inventory, history or update service
    // is slow, unavailable, or still starting.
    if (!isTauri()) {
      setDeviceError("Browser preview: launch the Tauri desktop app to use native features.");
      setModels([{ id: "ujani.mock.echo.v1", name: "UJANI Mock Echo (test adapter)", provider: "Built-in deterministic mock", available: true, is_mock: true, required_capabilities: ["cpu"], status: "Browser preview only — mock" }]);
    }
  }, []);

  useEffect(() => {
    if (!isTauri()) return;
    let cancelled = false;
    setHistoryBusy(true);
    const settingsRequest = invoke<HistorySettings>("get_task_history_settings")
      .then((settings) => { if (!cancelled) setHistorySettings(settings); })
      .catch((error) => {
        if (!cancelled) setHistoryError("History settings unavailable: " + String(error));
      });
    const entriesRequest = invoke<HistoryEntry[]>("list_task_history")
      .then((entries) => { if (!cancelled) setPersistentHistory(entries); })
      .catch((error) => {
        if (!cancelled) setHistoryError("Saved task entries unavailable: " + String(error));
      });
    Promise.all([settingsRequest, entriesRequest]).finally(() => {
      if (!cancelled) setHistoryBusy(false);
    });
    return () => { cancelled = true; };
  }, []);

  useEffect(() => {
    if (!isTauri()) return;
    // Registration is asynchronous; the helper immediately stops a listener
    // that resolves after React has already cleaned up this effect.
    return subscribeWithCleanup(
      listen<TaskProgressEvent>("ujani-task-progress", (event) => {
        const progress = event.payload;
        if (progress.stage === "receipt_recovered") {
          setReceiptWarnings((current) => current.filter((item) => item.task_id !== progress.task_id));
          return;
        }
        setTaskProgress(progress);
        if (progress.stage === "receipt_warning") {
          setReceiptWarnings((current) => [...current.filter((item) => item.task_id !== progress.task_id), progress]);
        }
      }),
      (error) => setOllamaError(String(error)),
    );
  }, []);

  useEffect(() => {
    if (!isTauri()) return;
    let cancelled = false;
    let unlisten: (() => void) | undefined;
    listen<ChatDeltaEvent>("ujani-chat-delta", (event) => {
      pendingChatDeltaRef.current += event.payload.delta;
      if (chatDeltaFrameRef.current !== null) return;
      chatDeltaFrameRef.current = window.requestAnimationFrame(() => {
        chatDeltaFrameRef.current = null;
        const pending = pendingChatDeltaRef.current;
        pendingChatDeltaRef.current = "";
        if (pending) setLocalStreamingText((current) => current + pending);
      });
    }).then((stop) => {
      if (cancelled) stop();
      else unlisten = stop;
    }).catch((error) => {
      if (!cancelled) setOllamaError("Local response stream unavailable: " + String(error));
    });
    return () => {
      cancelled = true;
      unlisten?.();
      if (chatDeltaFrameRef.current !== null) {
        window.cancelAnimationFrame(chatDeltaFrameRef.current);
        chatDeltaFrameRef.current = null;
      }
      pendingChatDeltaRef.current = "";
    };
  }, []);

  async function loadDeviceInfo() {
    if (!isTauri() || device || deviceBusy) return;
    setDeviceBusy(true);
    setDeviceError("");
    try {
      setDevice(await invoke<DeviceInfo>("get_device_info"));
    } catch (error) {
      setDeviceError("Device information unavailable: " + String(error));
    } finally {
      setDeviceBusy(false);
    }
  }

  /** Navigate to local chat and refresh model availability when needed. */
  function openLocalChat() {
    setActiveSidebarSection("new-task");
    document.getElementById("local-ai-workspace")?.scrollIntoView({ behavior: "smooth", block: "start" });
    if (!ollamaStatus && !ollamaBusy) void refreshOllamaStatus();
  }

  /** Focus the shared task field without submitting or approving any work. */
  function openLocalTaskInput() {
    setActiveSidebarSection("new-task");
    const target = document.getElementById("task-request") as HTMLTextAreaElement | null;
    target?.scrollIntoView({ behavior: "smooth", block: "center" });
    target?.focus({ preventScroll: true });
    if (!ollamaStatus && !ollamaBusy) void refreshOllamaStatus();
  }

  function hideFirstRunGuide() {
    dismissFirstRunGuide();
    setShowFirstRunGuide(false);
  }

  function showFirstRunGuideAgain() {
    reopenFirstRunGuidePreference();
    setShowFirstRunGuide(true);
    setActiveSidebarSection("new-task");
    document.getElementById("new-task")?.scrollIntoView({ behavior: "smooth", block: "start" });
  }

  /** Open file tools without requiring a local model for file inspection. */
  function openFileTools() {
    setActiveSidebarSection("new-task");
    document.getElementById("document-workspace")?.scrollIntoView({ behavior: "smooth", block: "start" });
    // File inspection works without Ollama; check local AI only when the user opens file tools.
    if (!ollamaStatus && !ollamaBusy) void refreshOllamaStatus();
  }

  /** Open local setup guidance and lazily refresh device/model information. */
  function openLocalSetup(focusTarget = false) {
    setActiveSidebarSection("resources");
    const target = document.getElementById("local-resources");
    target?.scrollIntoView({ behavior: "smooth", block: "start" });
    if (focusTarget) target?.focus({ preventScroll: true });
    void loadDeviceInfo();
    if (!ollamaStatus && !ollamaBusy) void refreshOllamaStatus();
  }

  /** Refresh the opt-in setting independently from the encrypted history entries. */
  async function refreshPersistentHistory() {
    if (!isTauri()) return;
    setHistoryBusy(true); setHistoryError("");
    try {
      const settings = await invoke<HistorySettings>("get_task_history_settings");
      setHistorySettings(settings);
    } catch (error) {
      setHistoryError("History settings unavailable: " + String(error));
      setHistoryBusy(false);
      return;
    }
    try {
      setPersistentHistory(await invoke<HistoryEntry[]>("list_task_history"));
    } catch (error) {
      setHistoryError("Saved task entries unavailable: " + String(error));
    } finally { setHistoryBusy(false); }
  }

  async function refreshExecutionReceipts() {
    if (!isTauri() || receiptBusy) return;
    setReceiptBusy(true); setReceiptError("");
    try {
      const [status, entries] = await Promise.all([
        invoke<ReceiptLedgerStatus>("verify_execution_receipt_ledger"),
        invoke<ReceiptLedgerEntry[]>("list_execution_receipts")
      ]);
      setReceiptLedgerStatus(status);
      setExecutionReceipts(entries);
      if (!status.valid) setReceiptError("Receipt integrity verification failed. Entries are hidden; investigate the local security store.");
    } catch (error) {
      setReceiptError("Privacy receipts unavailable: " + String(error));
      setExecutionReceipts([]);
    } finally { setReceiptBusy(false); }
  }

  function exportExecutionReceipts() {
    if (!executionReceipts.length || receiptBusy || !receiptLedgerStatus?.valid) return;
    const exportedAt = new Date();
    const payload = JSON.stringify({
      export_schema_version: 1,
      exported_at: exportedAt.toISOString(),
      ledger_status: receiptLedgerStatus,
      entries: executionReceipts,
    }, null, 2);
    const objectUrl = URL.createObjectURL(new Blob([payload], { type: "application/json" }));
    const anchor = document.createElement("a");
    anchor.href = objectUrl;
    anchor.download = `ujani-execution-receipts-${exportedAt.toISOString().slice(0, 10)}.json`;
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    window.setTimeout(() => URL.revokeObjectURL(objectUrl), 1000);
  }

  async function togglePersistentHistory(enabled: boolean) {
    if (!isTauri() || historyBusy) return;
    setHistoryBusy(true); setHistoryError("");
    try {
      setHistorySettings(await invoke<HistorySettings>("set_task_history_enabled", { enabledValue: enabled }));
      setPersistentHistory(await invoke<HistoryEntry[]>("list_task_history"));
    } catch (error) { setHistoryError(String(error)); }
    finally { setHistoryBusy(false); }
  }

  /** Save a completed task only when the latest persisted opt-in setting allows it. */
  async function saveToPersistentHistory(prompt: string, output: string, kind: string, model: string) {
    if (!isTauri()) return;
    try {
      // Read the persisted opt-in setting at completion time; React state may
      // still be null or stale immediately after startup or a settings change.
      const settings = await invoke<HistorySettings>("get_task_history_settings");
      setHistorySettings(settings);
      if (!settings.enabled) {
        setPersistentHistory([]);
        return;
      }
      await invoke<number>("save_task_history", { prompt, output, mode: executionMode, model, kind });
      try {
        setPersistentHistory(await invoke<HistoryEntry[]>("list_task_history"));
      } catch (error) {
        setHistoryError("Task saved, but saved history could not be refreshed: " + String(error));
      }
    } catch (error) { setHistoryError("Could not save this task: " + String(error)); }
  }

  async function deletePersistentHistory(id: number) {
    try { await invoke("delete_task_history", { entryId: id }); setPersistentHistory(await invoke<HistoryEntry[]>("list_task_history")); }
    catch (error) { setHistoryError(String(error)); }
  }

  function exportPersistentHistory() {
    if (!persistentHistory.length || historyBusy) return;
    if (!window.confirm("Export saved prompts and results as readable, unencrypted JSON? Anyone with access to the exported file can read this history.")) return;
    const exportedAt = new Date();
    const payload = JSON.stringify({
      schema_version: 1,
      exported_at: exportedAt.toISOString(),
      entries: persistentHistory,
    }, null, 2);
    const objectUrl = URL.createObjectURL(new Blob([payload], { type: "application/json" }));
    const anchor = document.createElement("a");
    anchor.href = objectUrl;
    anchor.download = `ujani-history-${exportedAt.toISOString().slice(0, 10)}.json`;
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    window.setTimeout(() => URL.revokeObjectURL(objectUrl), 1000);
  }

  async function clearPersistentHistory() {
    // Native IPC owns the destructive-action confirmation; avoid a duplicate webview prompt.
    try { await invoke("clear_task_history"); setPersistentHistory([]); }
    catch (error) { setHistoryError(String(error)); }
  }

  async function refreshCapabilities() {
    if (!isTauri() || capabilityBusy) return;
    setCapabilityBusy(true); setCapabilityError(""); setTaskPlan(null);
    try {
      setCapabilitySnapshot(await invoke<CapabilitySnapshot>("get_capability_snapshot"));
    } catch (error) { setCapabilityError(String(error)); }
    finally { setCapabilityBusy(false); }
  }

  async function refreshToolCatalogue() {
    if (!isTauri() || toolCatalogueBusy) return;
    setToolCatalogueBusy(true); setToolCatalogueError("");
    try { setToolCatalogue(await invoke<ToolManifest[]>("get_tool_catalogue")); }
    catch (error) { setToolCatalogueError(String(error)); }
    finally { setToolCatalogueBusy(false); }
  }

  async function previewLocalPlan() {
    if (!isTauri() || capabilityBusy) return;
    setCapabilityBusy(true); setCapabilityError(""); setTaskPlan(null);
    try {
      setTaskPlan(await invoke<TaskPlan>("plan_local_operation", {
        operationId: plannedOperation, mode: executionMode
      }));
    } catch (error) { setCapabilityError(String(error)); }
    finally { setCapabilityBusy(false); }
  }


  async function previewDocumentWorkflow() {
    if (!isTauri() || workflowBusy) return;
    setWorkflowBusy(true); setWorkflowPlan(null); setCapabilityError("");
    const nodes: WorkflowNode[] = [
      { id: "analyse", operation_id: "file.analyze_text", depends_on: [] },
      { id: "summarise", operation_id: "document.summarize", depends_on: ["analyse"] },
      { id: "translate", operation_id: "translate.text", depends_on: ["summarise"] }
    ];
    try {
      setWorkflowPlan(await invoke<WorkflowPlan>("plan_task_workflow", { nodes, mode: executionMode }));
    } catch (error) { setCapabilityError(String(error)); }
    finally { setWorkflowBusy(false); }
  }

  async function pullLocalModel() {
    if (!isTauri() || !ollamaStatus?.available || modelPullBusy) {
      if (!ollamaStatus?.available) setModelPullError("Start Ollama before downloading a model. Downloads run only through the local Ollama service.");
      return;
    }
    const model = modelPullName.trim();
    if (!model || model.length > 128 || !/^[A-Za-z0-9][A-Za-z0-9._:/-]*$/.test(model) || model.includes("..")) {
      setModelPullError("Enter a valid Ollama model name, for example llama3.2 or qwen2.5:3b.");
      return;
    }
    const taskId = "model-pull-" + Date.now().toString(36);
    setActiveModelPullTaskId(taskId);
    setTaskProgress({ task_id: taskId, stage: "pull_starting", message: "Preparing local model download…", progress_percent: 0 });
    setModelPullBusy(true);
    setModelPullError("");
    try {
      await invoke("pull_ollama_model", { taskId, model, mode: executionMode });
      await refreshOllamaStatus();
      setOllamaModel(model);
    } catch (error) {
      setModelPullError(String(error));
    } finally {
      setModelPullBusy(false);
      setActiveModelPullTaskId(null);
    }
  }

  async function cancelModelPull() {
    if (!activeModelPullTaskId) return;
    try { await invoke<boolean>("cancel_active_task", { taskId: activeModelPullTaskId }); }
    catch (error) { setModelPullError("Could not cancel model download: " + String(error)); }
  }

  async function refreshOllamaStatus() {
    if (!isTauri() || ollamaBusy) return;
    setOllamaBusy(true);
    setOllamaError("");
    try {
      const status = await invoke<OllamaStatus>("get_ollama_status");
      setOllamaStatus(status);
      setModelRecommendation(status.recommendation);
      setRecommendationError("");
      const selectedModelStillInstalled = status.available
        && status.models.some((model) => model.name === ollamaModel);
      if (modelSelectionMode === "manual" && ollamaModel && !selectedModelStillInstalled) {
        // Preserve the user's manual-selection intent; never silently replace a removed model.
        setOllamaModel("");
        setOllamaError("Your manually selected model is no longer installed. Choose another model or select Automatic explicitly.");
      } else if (modelSelectionMode === "auto" && ollamaModel && !selectedModelStillInstalled) {
        // Clear a stale choice, but require an explicit confirmation before selecting its replacement.
        setOllamaModel("");
      }
      if (!status.available) {
        setOllamaError("Ollama is not responding at 127.0.0.1:11434. Start the local Ollama application and retry.");
      } else if (status.models.length === 0) {
        setOllamaError("Ollama is running, but no models are installed. Open a terminal and run: ollama pull llama3.2");
      }
    } catch (error) {
      setOllamaError(`Could not refresh local Ollama status: ${String(error)}`);
    } finally {
      setOllamaBusy(false);
    }
  }

  async function refreshModelRecommendation() {
    if (!isTauri() || recommendationBusy) return;
    setRecommendationBusy(true); setRecommendationError("");
    try { setModelRecommendation(await invoke<ModelRecommendation>("get_model_recommendation")); }
    catch (error) { setRecommendationError(String(error)); }
    finally { setRecommendationBusy(false); }
  }

  async function executeValidatedDocumentWorkflow() {
    if (!isTauri() || workflowBusy || !fileText.trim() || !ollamaModel) return;
    if (executionMode !== "fortress" && executionMode !== "smart") { setCapabilityError("This executable workflow is local-only. Select Fortress or Smart."); return; }
    const taskId = `document-workflow-${crypto.randomUUID()}`;
    setActiveWorkflowTaskId(taskId);
    setWorkflowBusy(true); setCapabilityError(""); setWorkflowExecution(null);
    try {
      const execution = await invoke<WorkflowExecution>("execute_document_workflow", {
        taskId,
        fileName: fileAnalysis?.file_name || "selected-document.txt",
        content: fileText, mode: executionMode, model: ollamaModel,
        translationLanguage: translateSummary ? targetLanguage : null
      });
      setWorkflowExecution(execution);
      await saveToPersistentHistory("Document workflow: " + (fileAnalysis?.file_name || "selected document"), execution.result.summary, "document", execution.result.model);
      setFileSummary(execution.result.summary);
      setFileTranslatedSummary(execution.result.translated_summary || "");
      setFilePipelineMeta(`${execution.result.chunks_processed}/${execution.result.total_chunks} sections · validated order: ${execution.plan.ordered_node_ids.join(" → ")}`);
    } catch (error) { setCapabilityError(String(error)); }
    finally { setWorkflowBusy(false); setActiveWorkflowTaskId(null); }
  }

  async function cancelDocumentWorkflow() {
    if (!activeWorkflowTaskId) return;
    try { await invoke<boolean>("cancel_active_task", { taskId: activeWorkflowTaskId }); }
    catch (error) { setCapabilityError("Could not cancel document workflow: " + String(error)); }
  }

  async function previewRoute() {
    if (!request.trim() || routeBusy) return;
    setRouteBusy(true); setRouteError(""); setRouteDecision(null);
    try {
      if (!isTauri()) {
        setRouteDecision({
          mode: executionMode, action: "blocked",
          allowed: false, external_data_transfer_permitted: false, collaboration_rounds: 0,
          reason: "Browser preview cannot evaluate native capabilities. Open the desktop runtime for policy evaluation.",
          enforcement_boundary_required: true
        });
        return;
      }
      // Use the same live OS/runtime capability inventory as native execution.
      // A CPU alone is not sufficient: local chat also needs the local model service.
      const snapshot = await invoke<CapabilitySnapshot>("get_capability_snapshot");
      setCapabilitySnapshot(snapshot);
      const operation = snapshot.operations.find((item) => item.id === "local.ai.generate");
      const args = {
        taskId: "desktop-task-preview",
        operation: "local.ai.generate",
        mode: executionMode,
        requiredCapabilities: operation?.required_capabilities ?? ["cpu", "ollama.local"],
        availableCapabilities: snapshot.capabilities
          .filter((item) => item.state === "available")
          .map((item) => item.id),
        localMemoryRequiredMb: operation?.minimum_available_memory_mb ?? 512,
        availableMemoryMb: snapshot.available_memory_mb,
        externalDataApproved: externalApproved,
        requestedCollaborationRounds: 2
      };
      setRouteDecision(await invoke<RouteDecision>("evaluate_task_route", args));
    } catch (error) { setRouteError(String(error)); }
    finally { setRouteBusy(false); }
  }

  async function runLocalAi() {
    if (!request.trim() || aiBusy) return;
    if (executionMode !== "fortress" && executionMode !== "smart") {
      setOllamaError("Real local inference is available in Fortress and Smart only. Worker and Partner are preview-only in this build; use Smart for optional BYOK cloud processing.");
      return;
    }
    if (!ollamaModel) { setOllamaError("Install and start Ollama, then pull a model before running local AI."); return; }
    const chatPrompt = composeConversationPrompt(localChatMessages, request);
    const userMessage = request.trim();
    const taskId = "local-ai-" + Date.now().toString(36);
    setActiveTaskId(taskId);
    pendingChatDeltaRef.current = "";
    if (chatDeltaFrameRef.current !== null) { window.cancelAnimationFrame(chatDeltaFrameRef.current); chatDeltaFrameRef.current = null; }
    setLocalStreamingText("");
    setTaskProgress({ task_id: taskId, stage: "starting", message: "Starting local task…", progress_percent: 5 });
    setAiBusy(true); setOllamaError(""); setAiResult(null); setLocalCapacityFallbackNotice("");
    try {
      const result = await invoke<AiTaskResult>("execute_local_ai_task", { taskId, prompt: chatPrompt, mode: executionMode, model: ollamaModel });
      setAiResult(result);
      setLocalStreamingText("");
      setLocalChatMessages((messages) => [...messages, { role: "user", content: userMessage }, { role: "assistant", content: result.output }]);
      await saveToPersistentHistory(userMessage, result.output, "chat", result.model);
      setRequest("");
    } catch (error) {
      const message = String(error);
      setOllamaError(message);
      const capacityFailure = /available RAM|local task queue is full|another local inference task is using|device capacity/i.test(message);
      if (capacityFailure) {
        setLocalCapacityFallbackNotice(
          executionMode === "fortress"
            ? "Local capacity is currently insufficient. Fortress mode is local-only, so UJANI will not offer or send this task to an external provider."
            : "Local capacity is currently insufficient or occupied. No data has been sent externally. If you want online assistance, review the exact conversation, provider, model, data-retention terms and cost below, then explicitly approve this task."
        );
      }
    }
    finally { pendingChatDeltaRef.current = ""; if (chatDeltaFrameRef.current !== null) { window.cancelAnimationFrame(chatDeltaFrameRef.current); chatDeltaFrameRef.current = null; } setAiBusy(false); setActiveTaskId(null); setLocalStreamingText(""); }
  }

  async function cancelLocalAi() {
    if (!activeTaskId) return;
    try { await invoke<boolean>("cancel_active_task", { taskId: activeTaskId }); }
    catch (error) { setOllamaError("Cancellation failed: " + String(error)); }
  }

  async function handleTextFile(event: import("react").ChangeEvent<HTMLInputElement>) {
    const input = event.currentTarget;
    const file = input.files?.[0];
    if (!file) return;
    input.value = ""; // Permit selecting the same file again after an error or retry.
    setFileError(""); setFileAnalysis(null); setFileText(""); setFileSummary(""); setFilePipelineMeta(""); setFileTranslatedSummary("");
    if (file.size > 1024 * 1024) { setFileError("Text files are limited to 1 MiB."); return; }
    if (!isTauri()) { setFileError("Launch the Tauri desktop app to process files."); return; }
    try { const content = await file.text(); setFileText(content); setFileAnalysis(await invoke<FileAnalysis>("analyze_text_file", { fileName: file.name, content })); }
    catch (error) { setFileError(String(error)); }
  }

  // The native Rust command opens the OS folder dialog; the webview never supplies a path.
  async function handleFolderSelection() {
    setFolderResults([]);
    setFolderError("");
    setFolderNotice("");
    if (!isTauri()) { setFolderError("Launch the Tauri desktop app to select a folder."); return; }
    if (executionMode !== "fortress" && executionMode !== "smart") {
      setFolderError("Folder processing is local-only. Select Fortress or Smart.");
      return;
    }
    const taskId = `folder-import-${crypto.randomUUID()}`;
    setActiveFolderTaskId(taskId);
    setFolderBusy(true);
    try {
      const result = await invoke<FolderImportResult>("process_selected_folder", {
        taskId,
        mode: executionMode,
        model: ollamaStatus?.available ? ollamaModel : ""
      });
      if (result.cancelled) return;
      setFolderResults(result.files);
      if (result.skipped_file_count > 0) {
        const count = result.skipped_file_count;
        const names = result.skipped_file_names.join(", ");
        const additional = count - result.skipped_file_names.length;
        const omitted = additional > 0 ? `, and ${additional} more` : "";
        setFolderNotice(`Skipped non-portable file name${count === 1 ? "" : "s"}: ${names}${omitted}. Rename them using portable file names and retry.`);
      }
      for (const item of result.files) {
        if (item.summary) {
          await saveToPersistentHistory("Folder document: " + item.file_name, item.summary, "document", ollamaModel || "analysis-only");
        }
      }
      if (result.files.length === 0 && result.skipped_file_count === 0) {
        setFolderError("No supported text files were found in the selected folder.");
      }
    } catch (error) {
      setFolderError(String(error));
    } finally {
      setFolderBusy(false);
      setActiveFolderTaskId(null);
    }
  }

  /** Requests cancellation of the active folder import and reports if it has not started yet. */
  async function cancelFolderImport() {
    if (!activeFolderTaskId) return;
    try {
      const cancelled = await invoke<boolean>("cancel_active_task", { taskId: activeFolderTaskId });
      if (!cancelled) {
        setFolderError("Folder import is not active yet. Please wait briefly and try cancelling again.");
      }
    } catch (error) {
      setFolderError("Could not cancel folder import: " + String(error));
    }
  }

  async function summarizeFile() {
    if (!fileText || !fileAnalysis || summaryBusy) return;
    if (new TextEncoder().encode(fileText).length > 256 * 1024) {
      setFileError("The integrated AI pipeline is limited to 256 KiB per document. Basic text analysis remains available up to 1 MiB.");
      return;
    }
    if (!ollamaModel || !ollamaStatus?.available) { setFileError("Start local Ollama and select an installed model to run the document pipeline."); return; }
    if (executionMode !== "fortress" && executionMode !== "smart") { setFileError("The local document pipeline is available in Fortress and Smart only."); return; }
    const taskId = "document-" + Date.now().toString(36);
    setActiveDocumentTaskId(taskId);
    setSummaryBusy(true); setFileError(""); setFileSummary(""); setFilePipelineMeta("");
    try {
      const result = await invoke<DocumentPipelineResult>("process_selected_document", {
        taskId, fileName: fileAnalysis.file_name, content: fileText, mode: executionMode, model: ollamaModel,
        translationLanguage: translateSummary ? targetLanguage : null
      });
      setFileAnalysis(result.analysis);
      setFileSummary(result.summary);
      setFilePipelineMeta(`Processed ${result.chunks_processed} of ${result.total_chunks} sections · ${result.source_text_bytes.toLocaleString()} source bytes · ${result.execution_location}`);
      setFileTranslatedSummary(result.translated_summary ?? "");
      await saveToPersistentHistory("Document: " + fileAnalysis.file_name, result.summary, "document", result.model);
    } catch (error) { setFileError(String(error)); }
    finally { setSummaryBusy(false); setActiveDocumentTaskId(null); }
  }

  async function handlePdfFile(event: import("react").ChangeEvent<HTMLInputElement>) {
    const input = event.currentTarget;
    const file = input.files?.[0];
    if (!file) return;
    input.value = ""; // Clear before early returns so the same PDF can be retried.
    setFileError(""); setFileAnalysis(null); setFileSummary(""); setFilePipelineMeta(""); setFileTranslatedSummary("");
    if (file.size === 0) { setFileError("The selected PDF is empty."); return; }
    if (file.size > 10 * 1024 * 1024) { setFileError("PDF files are limited to 10 MiB."); return; }
    if (!isTauri()) { setFileError("Launch the Tauri desktop app to extract PDF text."); return; }
    if (!ollamaStatus?.available || !ollamaModel) { setFileError("Start local Ollama and select a model before processing a PDF."); return; }
    if (executionMode !== "fortress" && executionMode !== "smart") { setFileError("PDF processing is available in Fortress and Smart only."); return; }
    // A fresh cryptographic ID prevents a late cancel from a prior attempt matching this upload.
    const taskId = "pdf-" + crypto.randomUUID();
    const readController = new AbortController();
    pdfReadControllerRef.current = readController;
    setActiveDocumentTaskId(taskId);
    setSummaryBusy(true);
    try {
      const dataBase64 = await readFileAsBase64(file, readController.signal, () => {
        // Clear the read phase before resolving so a cancel in the promise handoff
        // queues a native cancellation instead of aborting an already-finished reader.
        if (pdfReadControllerRef.current === readController) pdfReadControllerRef.current = null;
      });
      const result = await invoke<DocumentPipelineResult>("process_selected_pdf", {
        taskId, fileName: file.name, dataBase64, mode: executionMode, model: ollamaModel,
        translationLanguage: translateSummary ? targetLanguage : null
      });
      setFileAnalysis(result.analysis);
      setFileSummary(result.summary);
      setFilePipelineMeta(`Processed ${result.chunks_processed} of ${result.total_chunks} sections · ${result.source_text_bytes.toLocaleString()} extracted bytes · ${result.execution_location}`);
      setFileTranslatedSummary(result.translated_summary ?? "");
      await saveToPersistentHistory("PDF: " + file.name, result.summary, "pdf", result.model);
      setFileText("");
    } catch (error) { setFileError(String(error)); }
    finally {
      if (pdfReadControllerRef.current === readController) pdfReadControllerRef.current = null;
      setSummaryBusy(false);
      setActiveDocumentTaskId(null);
    }
  }

  async function cancelDocumentTask() {
    if (!activeDocumentTaskId) return;
    const readController = pdfReadControllerRef.current;
    if (readController) {
      readController.abort();
      pdfReadControllerRef.current = null;
      return;
    }
    try {
      const cancelled = await invoke<boolean>("cancel_active_task", { taskId: activeDocumentTaskId });
      if (!cancelled) setFileError("The document task was not active when cancellation was requested.");
    } catch (error) { setFileError("Could not cancel document task: " + String(error)); }
  }

  async function cancelTranslationTask() {
    if (!activeTranslationTaskId) return;
    try { await invoke<boolean>("cancel_active_task", { taskId: activeTranslationTaskId }); }
    catch (error) { setOllamaError("Could not cancel translation: " + String(error)); }
  }

  async function translateLocally() {
    if (!translationText.trim() || translationBusy) return;
    if (!isTauri() || !ollamaStatus?.available || !ollamaModel) { setOllamaError("Local translation requires the desktop app and a running Ollama model."); return; }
    if (executionMode !== "fortress" && executionMode !== "smart") { setOllamaError("Local translation is available in Fortress and Smart only."); return; }
    const taskId = "translation-" + Date.now().toString(36);
    setActiveTranslationTaskId(taskId);
    setTranslationBusy(true); setTranslationResult(""); setOllamaError("");
    try {
      const translated = await invoke<string>("translate_text_local", {
        taskId, text: translationText, targetLanguage, mode: executionMode, model: ollamaModel
      });
      setTranslationResult(translated);
      await saveToPersistentHistory("Translate to " + targetLanguage + ": " + translationText.slice(0, 200), translated, "translation", ollamaModel);
    } catch (error) { setOllamaError(String(error)); }
    finally { setTranslationBusy(false); setActiveTranslationTaskId(null); }
  }

  async function handleImageFile(event: import("react").ChangeEvent<HTMLInputElement>) {
    const input = event.currentTarget;
    const file = input.files?.[0];
    if (!file) return;
    input.value = ""; // Permit selecting the same screenshot again after a failed attempt.
    setFileError(""); setImageInfo(null);
    if (file.size > 20 * 1024 * 1024) { setFileError("Images are limited to 20 MiB."); return; }
    if (!isTauri()) { setFileError("Launch the Tauri desktop app to inspect images."); return; }
    try {
      const data = Array.from(new Uint8Array(await file.slice(0, 64 * 1024).arrayBuffer()));
      setImageInfo(await invoke<ImageInfo>("inspect_image_file", { fileName: file.name, data, fileSizeBytes: file.size }));
    } catch (error) { setFileError(String(error)); }
  }

  async function runTask() {
    if (!import.meta.env.DEV) {
      setResult({ operation: "local.task", output: "The deterministic word-count demonstration is available only in development builds. Use Local AI or Everyday Tools for production tasks.", execution: "Unavailable in production" });
      return;
    }
    const text = request.trim();
    if (!text || busy) return;
    setBusy(true);
    setResult(null);
    try {
      const output: RunResult = isTauri()
        ? await invoke<RunResult>("run_local_task", { request: text })
        : { operation: "local.word_count", output: `Local preview completed. Your request contains ${text.split(/\s+/).length} words. This is a demo tool, not an AI model.`, execution: "Browser demo (not a native device runtime)" };
      setResult(output);
      setHistory((items) => [text, ...items].slice(0, 5));
    } catch (error) {
      setResult({ operation: "local.task", output: `Task failed safely: ${String(error)}`, execution: "Local" });
    } finally {
      setBusy(false);
    }
  }

  async function runModel() {
    if (!import.meta.env.DEV) {
      setModelError("The deterministic mock adapter is disabled in release builds.");
      return;
    }
    const text = request.trim();
    if (!text || modelBusy) return;
    setModelBusy(true);
    setModelResult(null);
    setModelError("");
    try {
      if (!isTauri()) {
        setModelResult({ model_id: "ujani.mock.echo.v1", model_name: "UJANI Mock Echo (test adapter)", output: `MOCK RESPONSE — no model inference occurred. Browser preview received ${text.length} characters locally: ${text}`, execution: "Browser deterministic mock", is_mock: true });
      } else {
        const modelId = selectedModel === "auto" ? "auto" : selectedModel;
        setModelResult(await invoke<InferenceResult>("run_local_model_task", { modelId, prompt: text }));
      }
    } catch (error) {
      setModelError(`Local model task failed: ${String(error)}`);
    } finally {
      setModelBusy(false);
    }
  }

  async function saveCloudBudgetLimit() {
    const limit = Number(cloudBudgetLimitInput);
    if (!Number.isSafeInteger(limit) || limit < 10_000 || limit > 5_000_000) {
      setCloudBudgetError("Choose a whole-number daily limit between 10,000 and 5,000,000 tokens.");
      return;
    }
    setCloudBudgetBusy(true); setCloudBudgetError("");
    try {
      const status = await invoke<CloudBudgetStatus>("set_cloud_budget_limit", { dailyLimitTokens: limit });
      setCloudBudgetStatus(status);
      setCloudBudgetLimitInput(String(status.daily_limit_tokens));
    } catch (error) { setCloudBudgetError(String(error)); }
    finally { setCloudBudgetBusy(false); }
  }

  async function runCloudAi() {
    if (!isTauri() || !request.trim() || cloudBusy) return;
    if (executionMode !== "smart") {
      setCloudError("The BYOK cloud gateway is available in Smart mode only. Worker and Partner workflows are preview-only; Fortress blocks UJANI cloud requests, but OS-wide network isolation is not yet enforced.");
      return;
    }
    if (cloudDataClassification === "unclassified") {
      setCloudError("Choose a data classification before requesting external processing. UJANI does not classify content automatically.");
      return;
    }
    if (cloudDataClassification === "confidential" || cloudDataClassification === "restricted") {
      setCloudError("Confidential and restricted data are blocked from the generic cloud gateway. Use a local route instead.");
      return;
    }
    if (!cloudConsent || cloudConsentSnapshot !== cloudApprovalSnapshot) {
      setCloudConsent(false); setCloudConsentSnapshot("");
      setCloudError("The prompt, provider endpoint, model, mode, or data classification changed after approval. Review the current task and approve it again.");
      return;
    }
    if (!cloudApiKey.trim()) { setCloudError("Enter your own provider API key. UJANI does not supply keys or credits."); return; }
    const userMessage = request.trim();
    const taskId = "cloud-ai-" + Date.now().toString(36);
    setActiveCloudTaskId(taskId);
    setTaskProgress({ task_id: taskId, stage: "cloud_starting", message: "Preparing approved cloud request…", progress_percent: 5 });
    setCloudBusy(true); setCloudError(""); setCloudResult("");
    try {
      const response = await invoke<string>("execute_cloud_ai_task", { taskId, endpoint: cloudEndpoint, model: cloudModel, apiKey: cloudApiKey, prompt: cloudConversationPrompt, mode: executionMode, externalDataApproved: cloudConsent, dataClassification: cloudDataClassification, tokenParameter: cloudTokenParameter });
      setCloudResult(response);
      setCloudChatMessages((messages) => [...messages, { role: "user", content: userMessage }, { role: "assistant", content: response }]);
      setRequest("");
    } catch (error) { setCloudError(String(error)); }
    finally {
      setCloudBusy(false); setActiveCloudTaskId(null); setCloudApiKey(""); setCloudConsent(false); setCloudConsentSnapshot("");
      invoke<CloudBudgetStatus>("get_cloud_budget_status").then(setCloudBudgetStatus).catch(() => undefined);
    }
  }

  async function cancelCloudAi() {
    if (!activeCloudTaskId) return;
    try { await invoke<boolean>("cancel_active_task", { taskId: activeCloudTaskId }); }
    catch (error) { setCloudError("Cloud cancellation failed: " + String(error)); }
  }

  const memory = device ? `${(device.total_memory_mb / 1024).toFixed(1)} GB` : "—";
  const selected = models.find((model) => model.id === selectedModel);
  const platformInstallHint = device?.os?.toLowerCase().includes("windows")
    ? "Windows: download and run the official OllamaSetup.exe installer."
    : device?.os?.toLowerCase().includes("darwin") || device?.os?.toLowerCase().includes("mac")
      ? "macOS: download the official Ollama app and move it to Applications."
      : device?.os?.toLowerCase().includes("linux")
        ? "Linux: follow the official Linux installation instructions on the Ollama download page."
        : "Choose your operating system on the official Ollama download page.";
  return <main className="shell">
    <UpdateNotice />
    <aside className="sidebar">
      <div className="brand"><div className="brand-mark">U</div><div><b>UJANI</b><small>PUBLIC AI</small></div></div>
      <nav aria-label="Workspace navigation">
        <div className="nav-label">WORKSPACE</div>
        <button
          type="button"
          className={`nav ${activeSidebarSection === "new-task" ? "active" : ""}`}
          aria-label="New task"
          aria-current={activeSidebarSection === "new-task" ? "page" : undefined}
          onClick={(event) => {
            setActiveSidebarSection("new-task");
            const target = document.getElementById("new-task");
            target?.scrollIntoView({ behavior: "smooth", block: "start" });
            if (event.detail === 0) target?.focus({ preventScroll: true });
          }}
        >
          <Sparkles size={17}/> New task
        </button>
        <button
          type="button"
          className={`nav ${activeSidebarSection === "activity" ? "active" : ""}`}
          aria-label="Activity"
          aria-current={activeSidebarSection === "activity" ? "page" : undefined}
          onClick={(event) => {
            setActiveSidebarSection("activity");
            const target = document.getElementById("activity-panel");
            target?.scrollIntoView({ behavior: "smooth", block: "start" });
            if (event.detail === 0) target?.focus({ preventScroll: true });
          }}
        >
          <Activity size={17}/> Activity
        </button>
        <button
          type="button"
          className={`nav ${activeSidebarSection === "security-centre" ? "active" : ""}`}
          aria-label="Security Centre"
          aria-current={activeSidebarSection === "security-centre" ? "page" : undefined}
          onClick={(event) => {
            setActiveSidebarSection("security-centre");
            const target = document.getElementById("security-centre");
            target?.scrollIntoView({ behavior: "smooth", block: "start" });
            if (event.detail === 0) target?.focus({ preventScroll: true });
          }}
        >
          <ShieldCheck size={17}/> Security Centre
        </button>
        <button
          type="button"
          className={`nav ${activeSidebarSection === "features" ? "active" : ""}`}
          aria-label="Feature and Permissions Centre"
          aria-current={activeSidebarSection === "features" ? "page" : undefined}
          onClick={(event) => {
            setActiveSidebarSection("features");
            const target = document.getElementById("feature-permissions-centre");
            target?.scrollIntoView({ behavior: "smooth", block: "start" });
            if (event.detail === 0) target?.focus({ preventScroll: true });
          }}
        >
          <ListChecks size={17}/> Features &amp; permissions
        </button>
        <button
          type="button"
          className={`nav ${activeSidebarSection === "resources" ? "active" : ""}`}
          aria-label="Local resources"
          aria-current={activeSidebarSection === "resources" ? "page" : undefined}
          onClick={(event) => {
            setActiveSidebarSection("resources");
            openLocalSetup(event.detail === 0);
          }}
        >
          <HardDrive size={17}/> Local resources
        </button>
        <button type="button" className={`nav ${activeSidebarSection === "integrations" ? "active" : ""}`} aria-label="Integration directory" aria-current={activeSidebarSection === "integrations" ? "page" : undefined} onClick={(event) => { setActiveSidebarSection("integrations"); const target = document.getElementById("integration-directory"); target?.scrollIntoView({ behavior: "smooth", block: "start" }); if (event.detail === 0) target?.focus({ preventScroll: true }); }}>
          <ExternalLink size={17}/> Integrations
        </button>
        <button type="button" className={`nav ${activeSidebarSection === "help-support" ? "active" : ""}`} aria-label="Help and support" aria-current={activeSidebarSection === "help-support" ? "page" : undefined} onClick={(event) => { setActiveSidebarSection("help-support"); const target = document.getElementById("help-support"); target?.scrollIntoView({ behavior: "smooth", block: "start" }); if (event.detail === 0) target?.focus({ preventScroll: true }); }}>
          <CircleHelp size={17}/> Help &amp; support
        </button>
      </nav>
      <div className="sidebar-bottom"><ShieldCheck size={17}/><span>Local-first mode<br/><small>Your device, your control</small></span></div>
    </aside>
    <section className="main">
      <header><div><span className="eyebrow">PERSONAL AI RUNTIME</span><h1>Make your device work smarter.</h1><p>Start locally. Keep control. Ask for outside help only when you choose.</p></div><div className="status"><span/> PRE-ALPHA</div></header>
      <div className="notice"><LockKeyhole size={17}/><span><b>Local-first by default.</b> Chat with a local model, or choose an online provider and approve each transfer. UJANI never silently switches your data to the cloud.</span></div>
      {receiptWarnings.length > 0 && <section className="receipt-warning-list" aria-live="assertive" aria-label="Privacy receipt warnings">
        {receiptWarnings.map((warning) => <div className="error" role="alert" key={warning.task_id}>
          <b>Privacy receipt warning</b>
          <p>{warning.message}</p>
          <button type="button" className="model-run" onClick={() => setReceiptWarnings((current) => current.filter((item) => item.task_id !== warning.task_id))}>Dismiss warning</button>
        </div>)}
      </section>}
      <LocalFinder />
      <EverydayTools />
      <ReminderCentre />
      <EverydayWritingActions onChoose={(prompt) => {
        setRequest(prompt);
        document.getElementById("chat-workspace")?.scrollIntoView({ behavior: "smooth", block: "start" });
        document.getElementById("task-request")?.focus({ preventScroll: true });
      }} />
      <SecurityCentre />
      <FeaturePermissionsCentre />
      <IntegrationDirectory />
      <section className="launcher-section" id="new-task" tabIndex={-1} aria-labelledby="launcher-title">
        <div className="section-heading"><div><h2 id="launcher-title">How would you like to work?</h2><p>Choose a workspace. You can change modes at any time.</p></div><span className="muted">QUICK START</span></div>
        {showFirstRunGuide && <section className="first-run-guide" aria-labelledby="first-run-guide-title">
          <div className="first-run-guide-header">
            <div>
              <span className="first-run-eyebrow">WELCOME · FIRST USE</span>
              <h3 id="first-run-guide-title">Start with your own device</h3>
              <p>UJANI is local-first. These steps help you check your computer and choose a local model; they do not start a runtime, download a model, run inference or send a prompt.</p>
            </div>
            <button type="button" className="first-run-dismiss" onClick={hideFirstRunGuide}>Hide guide</button>
          </div>
          <ol className="first-run-steps">
            <li className="first-run-step">
              <span className="first-run-step-number">1</span>
              <div><b>Check this device</b><small>Read-only hardware details and a loopback-only Ollama availability check, started only when you choose it.</small>
                <button type="button" className="first-run-action" onClick={() => openLocalSetup()} disabled={!isTauri() || deviceBusy || ollamaBusy}>Check device &amp; local runtime</button>
              </div>
            </li>
            <li className="first-run-step">
              <span className="first-run-step-number">2</span>
              <div><b>Review local model choices</b><small>Inspect installed models, reported capabilities and conservative memory estimates before choosing one.</small>
                <button type="button" className="first-run-action" onClick={openLocalChat} disabled={!isTauri() || ollamaBusy}>Review installed models</button>
              </div>
            </li>
            <li className="first-run-step">
              <span className="first-run-step-number">3</span>
              <div><b>Start a local task</b><small>Write a task yourself. Nothing runs until you press its explicit Run button.</small>
                <button type="button" className="first-run-action" onClick={openLocalTaskInput} disabled={!isTauri()}>Write a task</button>
              </div>
            </li>
          </ol>
          <div className="first-run-status" role="status" aria-live="polite">
            <span><b>Local runtime</b>{ollamaBusy ? "Checking…" : ollamaStatus === null ? "Not checked" : ollamaStatus.available ? "Connected on this device" : "Not detected"}</span>
            <span><b>Installed models</b>{ollamaStatus === null ? "Not checked" : `${ollamaStatus.models.length} detected`}</span>
            <span><b>Model choice</b>{ollamaModel ? `${modelSelectionMode === "auto" ? "Automatic suggestion" : "Selected"}: ${ollamaModel}` : modelSelectionMode === "auto" ? "Automatic · no verified suggestion yet" : "Not selected"}</span>
          </div>
          {!isTauri() && <p className="first-run-privacy">Open the installed UJANI desktop app to check local hardware and Ollama. Browser preview cannot access native device services.</p>}
          <p className="first-run-privacy">Local execution is preferred. Online assistance is separate and requires fresh, task-specific approval; declining it never triggers a hidden cloud fallback.</p>
        </section>}
        <div className="launcher-grid">
          <button className="launcher-card launcher-primary" onClick={openLocalChat}>
            <span className="launcher-icon"><BrainCircuit size={21}/></span><b>Chat with my local AI</b><small>Use models running on this computer. No provider key or cloud transfer.</small><span className="launcher-action">Open local chat →</span>
          </button>
          <button className="launcher-card" onClick={() => document.getElementById("online-ai-workspace")?.scrollIntoView({ behavior: "smooth", block: "start" })}>
            <span className="launcher-icon"><Zap size={21}/></span><b>Chat with online AI</b><small>Use a hosted AI model over the internet. Bring a provider key or compatible API.</small><span className="launcher-action">Set up online chat →</span>
          </button>
          <button className="launcher-card" onClick={openFileTools}>
            <span className="launcher-icon"><HardDrive size={21}/></span><b>Work with my files</b><small>Analyze documents, PDFs, folders and image metadata using local tools.</small><span className="launcher-action">Open file tools →</span>
          </button>
          <button className="launcher-card" onClick={() => openLocalSetup()}>
            <span className="launcher-icon"><Cpu size={21}/></span><b>Set up local AI</b><small>Check Ollama, installed models, memory and available device capabilities.</small><span className="launcher-action">View device setup →</span>
          </button>
          <button className="launcher-card launcher-unavailable" disabled aria-describedby="advanced-mode-status">
            <span className="launcher-icon"><Monitor size={21}/></span><b>Worker mode</b><small>Use approved cloud plans while this device performs the authorised compute locally.</small><span className="launcher-action">Preview only · not available yet</span>
          </button>
          <button className="launcher-card launcher-unavailable" disabled aria-describedby="advanced-mode-status">
            <span className="launcher-icon"><Activity size={21}/></span><b>Partner mode</b><small>Iterate between local and approved external AI within explicit data and round limits.</small><span className="launcher-action">Preview only · not available yet</span>
          </button>
          <button className="launcher-card" onClick={() => window.dispatchEvent(new Event("ujani-check-updates"))}>
            <span className="launcher-icon"><CheckCircle2 size={21}/></span><b>Updates & releases</b><small>Check for a signed UJANI update and install it when available.</small><span className="launcher-action">Check for updates →</span>
          </button>
        </div>
        <p className="launcher-footnote" id="advanced-mode-status">Worker and Partner remain preview-only until authenticated gateways, signed task contracts, exact-scope consent, data/round quotas, cancellation, output verification and durable receipts are ready. Neither mode grants an external service free device control or automatic access to files/history.</p>
        <details className="result" style={{ marginTop: "0.75rem" }}>
          <summary><b>Worker and Partner mode — why these features are locked</b> <span className="muted">HIGH RISK · EXPLICIT APPROVAL REQUIRED</span></summary>
          <p><b>Worker mode</b> is intended to receive bounded, signed cloud plans or delegations while this device performs only approved, allow-listed local operations. An external service must never receive free device control, shell access or unrestricted file access.</p>
          <p><b>Partner mode</b> is intended for iterative, bounded collaboration between local AI and an approved cloud/partner service. Each outbound transfer requires explicit approval; rounds and data volume must be capped; the user must be able to cancel; returned outputs must be verified locally. Full files and conversation history must never be shared automatically.</p>
          <p><b>Why locked:</b> production gateways, signed structured-task verification, exact-scope consent enforcement, local capability checks, provider/task budgets, bounded inputs and outputs, timeouts, cancellation, output verification and durable audit receipts are not yet complete. Mode selection is not permission to transfer data.</p>
          <p><b>Administrator control:</b> a future administrator may configure approved providers, task classes, local-operation allow-lists and resource budgets. Administrator approval cannot replace the user's consent or bypass a missing security gate.</p>
          <p><b>Current status:</b> routing and draft task-contract foundations are present; production Worker cloud planning/delegation and Partner iteration workflows are not. These modes remain intentionally unavailable. Use local execution or explicitly approved Smart-mode BYOK cloud assistance instead.</p>
        </details>
      </section>
      <div className="section-heading"><div><h2>Your device</h2><p>Read-only system information</p></div><span className="muted">No background compute</span></div>
      <div className="metrics">
        <div className="metric"><Cpu/><small>PROCESSOR</small><b>{deviceBusy ? "Checking…" : device ? `${device.logical_cpus} logical cores` : "Not checked"}</b><span>{(device?.architecture ?? deviceError) || "Waiting for desktop runtime"}</span></div>
        <div className="metric"><HardDrive/><small>SYSTEM MEMORY</small><b>{memory}</b><span>{device ? `${(device.available_memory_mb / 1024).toFixed(1)} GB currently available` : "Native runtime required"}</span></div>
        <div className="metric"><Monitor/><small>PLATFORM</small><b>{device?.os ?? "Not detected"}</b><span>GPU / NPU detection not yet implemented</span></div>
      </div>
      <div className="model-box resource-box" id="local-resources" tabIndex={-1}>
        <div className="section-heading"><div><h2><Cpu size={18}/> Computer resource & capability centre</h2><p>Read-only information UJANI can use to select local work.</p></div><span className="muted">NO BACKGROUND COMPUTE</span></div>
        <div className="metrics">
          <div className="metric"><small>CPU</small><b>{device?.logical_cpus ?? "—"} logical cores</b><span>Available to local applications; usage is not reserved by UJANI.</span></div>
          <div className="metric"><small>AVAILABLE RAM</small><b>{device ? (device.available_memory_mb / 1024).toFixed(1) + " GB" : "—"}</b><span>Changes as other apps use memory.</span></div>
          <div className="metric"><small>OS LANGUAGE</small><b>{device?.system_locale ?? "Not detected"}</b><span>Detected preference only; not a translation engine.</span></div>
        </div>
        <div className="principle"><CheckCircle2/><div><b>Local AI compute</b><small>{ollamaStatus?.available ? "Ollama is available. Its configured backend may use CPU and supported GPU acceleration." : "Install Ollama to use local model inference."} UJANI does not currently detect GPU/NPU readiness itself.</small></div></div>
        <div className="principle"><ShieldCheck/><div><b>Operating-system services</b><small>UJANI can report OS and locale now. Direct speech, OCR, accessibility, translation packs and GPU APIs need separate platform adapters and permissions.</small></div></div>
        <div className="principle"><Monitor/><div><b>Browser capabilities</b><small>External web tools can be opened by choice. This version does not read browser tabs, use browser translation APIs, or transfer content automatically.</small></div></div>
      </div>
      <div className="model-box resource-box">
        <div className="section-heading">
          <div><h2><Cpu size={18}/> Capability registry & task planner</h2><p>Live, read-only capability checks and a safe plan preview. Planning never starts work.</p></div>
          <button className="model-run" onClick={refreshCapabilities} disabled={!isTauri() || capabilityBusy}>{capabilityBusy ? "Checking…" : "Refresh capabilities"}</button>
        </div>
        {capabilityError && <p className="error" role="alert">{capabilityError}</p>}
        {!isTauri() && <p className="muted">Open the desktop app to inspect real device capabilities and plan operations.</p>}
        <div className="capability-list">
          {(capabilitySnapshot?.capabilities ?? []).map((capability) => (
            <div className="principle" key={capability.id}>
              <span className={`dot ${capability.state === "available" ? "online" : ""}`}/>
              <div><b>{capability.id.replace(/[._]/g, " ")}</b><small>{capability.state.toUpperCase()} · {capability.detail} · Source: {capability.source}</small></div>
            </div>
          ))}
        </div>
        <label className="model-select">Preview a registered local operation
          <select value={plannedOperation} onChange={(event) => { setPlannedOperation(event.target.value); setTaskPlan(null); }}>
            {(capabilitySnapshot?.operations ?? []).map((operation) => <option key={operation.id} value={operation.id}>{operation.id} — {operation.description}</option>)}
          </select>
        </label>
        <button className="model-run" onClick={previewLocalPlan} disabled={!isTauri() || capabilityBusy}>{capabilityBusy ? "Planning…" : "Preview local task plan"}</button>
        {taskPlan && <div className="result">
          <div className="result-title"><ShieldCheck size={17}/> {taskPlan.accepted ? "Local plan ready" : "Plan not available"} <span>{taskPlan.execution_location}</span></div>
          <p>{taskPlan.reason}</p>
          <small>Required: {taskPlan.required_capabilities.join(", ") || "none"} · Missing: {taskPlan.missing_capabilities.join(", ") || "none"} · Available RAM: {taskPlan.available_memory_mb} MiB · Minimum preflight: {taskPlan.minimum_available_memory_mb} MiB · Execution started: no</small>
        </div>}

        <div className="result">
          <div className="result-title"><BrainCircuit size={17}/> Integrated workflow graph <span>SCHEMA V1</span></div>
          <p>Preview a three-step local workflow: analyse selected text → summarise with Ollama → translate with Ollama.</p>
          <button className="model-run" onClick={previewDocumentWorkflow} disabled={!isTauri() || workflowBusy}>{workflowBusy ? "Validating workflow…" : "Validate document workflow"}</button>
          {workflowPlan && <>
            <p>{workflowPlan.accepted ? "Workflow plan accepted." : "Workflow cannot be planned."} {workflowPlan.reason}</p>
            <small>Order: {workflowPlan.ordered_node_ids.join(" → ") || "Not available"} · Required: {workflowPlan.required_capabilities.join(", ") || "none"} · Conservative peak-memory preflight: {workflowPlan.estimated_peak_memory_mb} MiB · Available: {workflowPlan.available_memory_mb} MiB · Execution started: {workflowPlan.execution_started ? "yes" : "no"}</small>
          </>}
          <button className="model-run" onClick={executeValidatedDocumentWorkflow} disabled={!isTauri() || workflowBusy || !fileText.trim() || !ollamaStatus?.available || !ollamaModel || (executionMode !== "fortress" && executionMode !== "smart")}>{workflowBusy ? "Executing validated local workflow…" : "Execute validated workflow on selected text"}</button>
          {workflowBusy && activeWorkflowTaskId && <button className="model-run" onClick={cancelDocumentWorkflow}>Cancel document workflow</button>}
          {workflowExecution && <div className="result"><div className="result-title"><CheckCircle2 size={17}/> Workflow executed <span>LOCAL</span></div><p>{workflowExecution.result.summary}</p><small>Order: {workflowExecution.plan.ordered_node_ids.join(" → ")} · {workflowExecution.result.chunks_processed}/{workflowExecution.result.total_chunks} sections · {workflowExecution.result.model} · Execution started: yes</small>{workflowExecution.result.translated_summary && <p><b>Translation ({workflowExecution.result.translation_language}):</b> {workflowExecution.result.translated_summary}</p>}</div>}
          <small className="muted">Only this fixed, validated local sequence executes. It uses text already selected in the app; no arbitrary graph nodes, filesystem paths, shell commands or cloud requests are executed.</small>
        </div>
        <small className="muted">GPU/NPU are reported as unknown until verified. Memory thresholds are coarse preflight checks, not model-specific estimates or reservations. The planner supports local operations only; Worker/Partner gateway is not implemented.</small>
      </div>
      <div className="model-box resource-box" id="tool-catalogue">
        <div className="section-heading">
          <div><h2><HardDrive size={18}/> UJANI tool catalogue</h2><p>Small built-in catalogue loaded only when requested. Manifests describe capabilities; they do not grant permissions.</p></div>
          <button className="model-run" onClick={refreshToolCatalogue} disabled={!isTauri() || toolCatalogueBusy}>{toolCatalogueBusy ? "Loading…" : "Load tool catalogue"}</button>
        </div>
        {toolCatalogueError && <p className="error" role="alert">{toolCatalogueError}</p>}
        {!isTauri() && <p className="muted">Open the desktop application to load the native catalogue.</p>}
        {toolCatalogue && <div className="capability-list">
          {toolCatalogue.map((tool) => <div className="principle" key={tool.id}>
            <span className={`dot ${tool.adapter_available ? "online" : ""}`}/>
            <div><b>{tool.name} <small>v{tool.version}</small></b>
              <small>{tool.description}</small>
              <small>{tool.category.replace(/_/g, " ")} · {tool.execution.replace(/_/g, " ")} · Network: {tool.network} · {tool.adapter_available ? "Native adapter declared" : "Metadata only"}</small>
              <small>Permissions: {tool.permissions.join(", ") || "None declared"} · Limits: {Math.round(tool.budget.max_input_bytes / 1024)} KiB input / {tool.budget.max_memory_mb} MiB memory / {tool.budget.max_runtime_ms} ms</small>
            </div>
          </div>)}
        </div>}
        <small className="muted">This is a curated catalogue, not a claim that 100+ tools are already implemented. Runtime adapters still enforce their own permissions, validation, cancellation and limits.</small>
      </div>
      <div className="workspace" id="chat-workspace">
        <div className="task-panel">
          <div className="section-heading"><div><h2>What would you like to do?</h2><p>Enter a task, or continue in the local or online chat workspace below.</p></div><Zap size={20}/></div>
          <textarea id="task-request" value={request} onChange={(event) => setRequest(event.target.value)} placeholder="Describe a task… e.g. Explain how solar panels work." rows={5}/>
          {import.meta.env.DEV && <div className="controls"><label>Execution policy <select value={policy} onChange={(event) => setPolicy(event.target.value)}><option value="local">Local only</option><option value="ask" disabled>Ask before external help (coming soon)</option></select></label><button onClick={runTask} disabled={!request.trim() || busy}>{busy ? "Running demo…" : "Run word-count demo"} <Send size={15}/></button></div>}
          <div className="mode-panel">
            <div className="section-heading"><div><h2>Four execution modes</h2><p>Policy preview only — no cloud request is made.</p></div><ShieldCheck size={19}/></div>
            <label className="model-select">Execution mode
              <select value={executionMode} onChange={(event) => { setExecutionMode(event.target.value); setRouteDecision(null); }}>
                <option value="fortress">Fortress — local-only policy (OS isolation pending)</option>
                <option value="smart">Smart — local first (default)</option>
                <option value="worker">Worker — approved cloud plan + local compute (preview)</option>
                <option value="partner">Partner — bounded local/cloud collaboration (preview)</option>
              </select>
            </label>
            <label className="consent-row"><input type="checkbox" checked={externalApproved} onChange={(event) => { setExternalApproved(event.target.checked); setRouteDecision(null); }}/> I explicitly approve external data transfer for this task</label>
            <button className="model-run" onClick={previewRoute} disabled={!request.trim() || routeBusy}>{routeBusy ? "Evaluating policy…" : "Preview execution route"} <Send size={15}/></button>
            {routeError && <p className="error" role="alert">{routeError}</p>}
            {routeDecision && <div className="result"><div className="result-title"><ShieldCheck size={17}/> {routeDecision.action.replace(/_/g, " ")} <span>{routeDecision.allowed ? "Policy permits plan" : "Blocked / approval needed"}</span></div><p>{routeDecision.reason}</p><small>External transfer: {routeDecision.external_data_transfer_permitted ? "consented for a future gateway" : "not permitted"} · Rounds: {routeDecision.collaboration_rounds} · Enforcement boundary required: yes</small></div>}
            <small className="muted">Selecting a mode never grants consent by itself. Fortress policy preview does not disable OS networking. Worker and Partner remain preview-only until their signed-task, consent, quota, cancellation and verification gates are implemented.</small>
          </div>
          {result && <div className="result"><div className="result-title"><CheckCircle2 size={17}/> Demo result <span>{result.execution}</span></div><p>{result.output}</p><small>Operation: {result.operation}</small></div>}
          <div className="model-box" id="local-ai-workspace">
            <div className="section-heading"><div><h2><BrainCircuit size={18}/> Local Ollama AI chat</h2><p>Real inference through the local Ollama service</p></div><span className="muted">LOOPBACK ONLY</span></div>
            <div className="ollama-status"><span className={ollamaStatus?.available ? "dot online" : "dot"}/><div><b>Ollama: {ollamaBusy ? "Checking local service…" : ollamaStatus === null ? "Not checked yet" : ollamaStatus.available ? "Connected locally" : "Not detected"}</b><small>{ollamaBusy ? "Checking 127.0.0.1:11434…" : ollamaStatus === null ? "UJANI checks the local service only when you open Local AI or choose Refresh." : ollamaStatus.available ? ollamaStatus.models.length + " local model(s) detected at 127.0.0.1:11434" : "Install Ollama and start its local service. No remote endpoint is used."}</small></div></div>
            <button className="model-run" onClick={refreshOllamaStatus} disabled={!isTauri() || ollamaBusy}>{ollamaBusy ? "Checking Ollama…" : "Refresh Ollama status"}</button>
            {(!ollamaStatus?.available || ollamaStatus.models.length === 0) && <div className="install-guide">
              <b>Set up local AI on this PC</b>
              <p>{platformInstallHint}</p>
              <a href="https://ollama.com/download" target="_blank" rel="noreferrer">Download Ollama from the official website ↗</a>
              <p>After installation, open a terminal and download a model:</p>
              <code>ollama pull llama3.2</code>
              <p>Then keep Ollama running and use “Refresh Ollama status” above. Model files are downloaded separately from the Ollama application.</p>
              <a href="https://ollama.com/library" target="_blank" rel="noreferrer">Browse available models ↗</a>
            </div>}
            <div className="install-guide">
              <b>Local model resource advice (estimate only)</b>
              {modelRecommendation ? <>
                <p>{modelRecommendation.explanation}</p>
                <p>Available RAM: {typeof inventoryAvailableMemoryMb === "number" ? `${inventoryAvailableMemoryMb.toLocaleString()} MiB` : "Unknown"} · Advisory budget: {modelRecommendation.usable_memory_budget_mb.toLocaleString()} MiB</p>
                {modelRecommendation.recommended_model ? <p>Suggested installed model: <b>{modelRecommendation.recommended_model}</b></p> : <p>No installed model can currently be recommended from the available information.</p>}
                {modelRecommendation.candidates.slice(0,5).map(candidate => <p key={candidate.name}>{candidate.name}: {candidate.estimated_working_memory_mb===null?"unknown estimate":candidate.estimated_working_memory_mb.toLocaleString()+" MiB estimated"} · {candidate.estimated_to_fit?"within advisory budget":"not recommended"}</p>)}
                {modelRecommendation.recommended_model && <button className="model-run" onClick={() => { setModelSelectionMode("manual"); setOllamaModel(modelRecommendation.recommended_model!); setOllamaError(""); }}>Choose recommended / fast-fit (smallest model) · {modelRecommendation.recommended_model}</button>}
                {balancedFitModel && balancedFitModel.name !== modelRecommendation.recommended_model && <button className="model-run" onClick={() => { setModelSelectionMode("manual"); setOllamaModel(balancedFitModel.name); setOllamaError(""); }}>Choose balanced-fit model · {balancedFitModel.name}</button>}
                {largestFitModel && largestFitModel.name !== modelRecommendation.recommended_model && largestFitModel.name !== balancedFitModel?.name && <button className="model-run" onClick={() => { setModelSelectionMode("manual"); setOllamaModel(largestFitModel.name); setOllamaError(""); }}>Choose largest-fit model (quality-oriented proxy) · {largestFitModel.name}</button>}
                {fitModelCandidates.length > 0 && <small className="muted">Fast/smaller-fit, balanced and largest-fit choices are derived only from model size and RAM estimates. The largest model is not guaranteed to be higher quality, and none of these options is a speed or quality benchmark.</small>}
              </> : <p>{recommendationBusy ? "Checking installed models and available memory…" : "No model-fit estimate is available yet. You can retry the check."}</p>}
              {recommendationError && <p className="error" role="alert">Model advice unavailable: {recommendationError}</p>}
              <button className="model-run" onClick={refreshModelRecommendation} disabled={recommendationBusy}>{recommendationBusy?"Checking model advice…":"Refresh model advice"}</button>
            </div>
            <ModelCatalogue totalMemoryMb={device?.total_memory_mb} availableMemoryMb={inventoryAvailableMemoryMb ?? undefined} sampledAtUnixMs={ollamaStatus?.inventory.generated_at_unix_ms} os={device?.os} onChooseModel={(model) => { setModelPullName(model); setModelPullError(""); }} />
            <div className="install-guide">
              <b>Prepare a local model through Ollama</b>
              <p>UJANI-managed model downloads are temporarily disabled until UJANI can verify the exact upstream artifact digest, licence, download size and the Ollama daemon's actual model-store location and free space. This prevents an unverified download from filling a device's disk or installing an unexpected artifact.</p>
              <small className="muted">You can use the candidate name below to install through your own trusted Ollama interface after checking the source, licence and available storage. Then refresh UJANI's model inventory. No model is downloaded by UJANI from this screen.</small>
              <label className="model-select">Candidate model name for manual Ollama setup<input value={modelPullName} onChange={(event) => setModelPullName(event.target.value)} maxLength={128} placeholder="e.g. qwen3:0.6b" disabled={modelPullBusy}/></label>
              <button className="model-run" onClick={pullLocalModel} disabled={true}>UJANI-managed model download unavailable</button>
              {modelPullBusy && <><p className="progress" role="status">{taskProgress?.task_id === activeModelPullTaskId ? taskProgress.message + " " + taskProgress.progress_percent + "%" : "Ollama is downloading the model…"}</p><button className="model-run" onClick={cancelModelPull}>Cancel model download</button></>}
              {modelPullError && <p className="error" role="alert">{modelPullError}</p>}
              <small className="muted">Only download models from sources you trust. Review each model's license, size and hardware requirements before installing.</small>
            </div>
            <label className="model-select">Model selection
              <select
                value={modelSelectionMode === "auto" ? "__automatic__" : ollamaModel}
                onChange={(event) => {
                  if (event.target.value === "__automatic__") {
                    setModelSelectionMode("auto");
                    setOllamaModel("");
                    setAutoSelectionInitialized(false);
                    setOllamaError("");
                  } else {
                    setModelSelectionMode("manual");
                    setOllamaModel(event.target.value);
                    setOllamaError("");
                  }
                }}
                disabled={!ollamaStatus?.models.length}
              >
                {modelSelectionMode === "manual" && !ollamaModel && <option value="" disabled>Choose an installed model</option>}
                <option value="__automatic__">Automatic — reported chat capability + RAM fit</option>
                {ollamaStatus?.models.map((model) => <option key={model.name} value={model.name}>{model.name}</option>)}
              </select>
            </label>
            <small className="muted">
              {modelSelectionMode === "auto"
                ? (ollamaModel
                  ? `Automatic choice: ${ollamaModel}. Ollama reported chat support and the model fits an advisory RAM estimate; this is not a quality benchmark or runtime guarantee.`
                  : modelRecommendation?.recommended_model
                    ? `A new suggestion is available: ${modelRecommendation.recommended_model}. UJANI will not switch automatically; review and choose it explicitly.`
                    : "No inspected model currently has runtime-reported chat support plus an advisory RAM fit. Some installed models may remain uninspected; choose manually if you trust the model.")
                : (ollamaModel
                  ? `Manual choice: ${ollamaModel}. This preference is saved on this device.`
                  : "No model is selected. Choose an installed model or select Automatic explicitly.")}
            </small>
            {ollamaStatus?.inventory && <div className="install-guide">
              <b>Device and local model evidence</b>
              <p>Inventory v{ollamaStatus.inventory.schema_version} · Read-only discovery · Generated {new Date(ollamaStatus.inventory.generated_at_unix_ms).toLocaleTimeString()}</p>
              <p>Device: {ollamaStatus.inventory.platform.os}{ollamaStatus.inventory.platform.os_version ? ` ${ollamaStatus.inventory.platform.os_version}` : ""} · {ollamaStatus.inventory.platform.architecture} · {ollamaStatus.inventory.hardware.cpu_logical_cores ?? "Unknown"} logical CPU threads available to UJANI · RAM {ollamaStatus.inventory.hardware.memory_total_mb?.toLocaleString() ?? "Unknown"} MiB total / {ollamaStatus.inventory.hardware.memory_available_mb?.toLocaleString() ?? "Unknown"} MiB available</p>
              <p>Runtime: {inventoryRuntime ? `${inventoryRuntime.provider} ${inventoryRuntime.version || "(version unknown)"} · ${inventoryRuntime.availability} · ${inventoryRuntime.network_scope}` : "Ollama not detected"}</p>
              <p>Storage free: {ollamaStatus.inventory.hardware.storage_free_mb === null ? "Unknown (not measured)" : `${ollamaStatus.inventory.hardware.storage_free_mb.toLocaleString()} MiB`}</p>
              {ollamaStatus.inventory.hardware.accelerators.map((accelerator) => <p key={accelerator.kind}>{accelerator.kind.toUpperCase()}: {accelerator.evidence.confidence === "reported" ? "Ollama reported active GPU model use; total device VRAM is not known" : "Unknown — no supported evidence confirms availability"}</p>)}
              {selectedInventoryModel ? <p>Selected model: {selectedInventoryModel.display_name} · Family {selectedInventoryModel.family || "unknown"} · Context {selectedInventoryModel.context_length_tokens?.toLocaleString() || "unknown"} tokens · Reported capabilities: {selectedInventoryModel.capabilities.join(", ")} · Evidence: {selectedInventoryModel.evidence.source}/{selectedInventoryModel.evidence.confidence}</p> : <p>Selected model metadata: unknown or not inspected within the bounded discovery window.</p>}
              {selectedInventoryModelV2 ? <details className="model-catalogue-card">
                <summary>Additional evidence-qualified model details (inventory v2)</summary>
                <p>Model identity: {selectedInventoryModelV2.display_name} · Version/digest {selectedInventoryModelV2.version || "Unknown"} · Availability {selectedInventoryModelV2.availability} · Evidence {evidenceSummary(selectedInventoryModelV2.evidence)}</p>
                <p>Reported capabilities: {selectedInventoryModelV2.capabilities.length ? selectedInventoryModelV2.capabilities.map((capability) => `${capability.name}: ${capabilityStatusLabel(capability.status)} (${evidenceSummary(capability.evidence)})`).join("; ") : "Unknown — no capability metadata reported"}</p>
                <p>Context length: {formatOptionalNumber(selectedInventoryModelV2.context.max_tokens, "tokens")} · Evidence {evidenceSummary(selectedInventoryModelV2.context.evidence)}</p>
                <p>Tool use: {booleanCapabilityLabel(selectedInventoryModelV2.tool_use.supported)} · Evidence {evidenceSummary(selectedInventoryModelV2.tool_use.evidence)}</p>
                <p>Vision: {booleanCapabilityLabel(selectedInventoryModelV2.vision.supported)} · Maximum image size {formatOptionalBytes(selectedInventoryModelV2.vision.max_image_bytes)} · MIME types {selectedInventoryModelV2.vision.supported_mime_types.length ? selectedInventoryModelV2.vision.supported_mime_types.join(", ") : "Unknown"} · Evidence {evidenceSummary(selectedInventoryModelV2.vision.evidence)}</p>
                <p>Embeddings: {booleanCapabilityLabel(selectedInventoryModelV2.embeddings.supported)} · Dimensions {formatOptionalNumber(selectedInventoryModelV2.embeddings.dimensions, "dimensions")} · Evidence {evidenceSummary(selectedInventoryModelV2.embeddings.evidence)}</p>
                <p>Resource estimates: RAM {formatOptionalNumber(selectedInventoryModelV2.resource_estimates.minimum_memory_mb, "MiB")} · Accelerator RAM {formatOptionalNumber(selectedInventoryModelV2.resource_estimates.minimum_accelerator_memory_mb, "MiB")} · Storage {formatOptionalBytes(selectedInventoryModelV2.resource_estimates.minimum_storage_bytes)} · CPU threads {formatOptionalNumber(selectedInventoryModelV2.resource_estimates.recommended_cpu_threads, "threads")} · Evidence {evidenceSummary(selectedInventoryModelV2.resource_estimates.evidence)}</p>
                <p>Compatibility: {selectedInventoryModelV2.compatibility.status} · OS {selectedInventoryModelV2.compatibility.supported_os.length ? selectedInventoryModelV2.compatibility.supported_os.join(", ") : "Unknown"} · Architecture {selectedInventoryModelV2.compatibility.supported_architectures.length ? selectedInventoryModelV2.compatibility.supported_architectures.join(", ") : "Unknown"} · Required accelerators {selectedInventoryModelV2.compatibility.required_accelerator_kinds.length ? selectedInventoryModelV2.compatibility.required_accelerator_kinds.join(", ") : "Unknown"} · APIs {selectedInventoryModelV2.compatibility.required_accelerator_apis.length ? selectedInventoryModelV2.compatibility.required_accelerator_apis.join(", ") : "Unknown"} · Evidence {evidenceSummary(selectedInventoryModelV2.compatibility.evidence)}</p>
                <small className="muted">This metadata is read-only and evidence-qualified. Unknown values are not inferred. Memory/storage values are estimates, not benchmarks or guarantees; this panel does not change model selection or run inference.</small>
              </details> : <p>Additional model metadata (inventory v2): Unknown — unavailable or not inspected.</p>}
              <p>Runtime metadata inspected for {ollamaStatus.inventory.models.filter((model) => model.evidence.source === "runtime_metadata").length} of {ollamaStatus.inventory.models.length} installed models. Reasoning, coding and language quality are not inferred from model names; unknown remains unknown. Inventory contains no prompts, user files, local paths or credentials.</p>
            </div>}
            <button className="model-run" onClick={runLocalAi} disabled={!request.trim() || aiBusy || !ollamaStatus?.available || !ollamaModel || (executionMode !== "fortress" && executionMode !== "smart")}>{aiBusy ? "Running local model…" : "Run real local AI with Ollama"} <Send size={15}/></button>
            {aiBusy && <><p className="progress" role="status">{taskProgress?.task_id === activeTaskId ? taskProgress.message + " " + taskProgress.progress_percent + "%" : "Local task running…"}</p><button className="model-run" onClick={cancelLocalAi}>Cancel current task</button></>}
            {ollamaError && <p className="error" role="alert">{ollamaError}</p>}
            <div className="chat-thread" aria-live="polite">
              {localChatMessages.length === 0 && !aiBusy ? <p className="chat-empty">Your private local conversation will appear here. Recent turns are included as context for follow-up questions.</p> : localChatMessages.map((message, index) => <div className={`chat-message ${message.role}`} key={index}><b>{message.role === "user" ? "You" : "Local AI"}</b><ChatMessageContent content={message.content} /></div>)}
              {aiBusy && !aiResult && <div className="chat-message assistant" aria-label="Streaming local AI response"><b>Local AI · responding</b><ChatMessageContent content={localStreamingText || "Waiting for the first response chunk…"} /></div>}
            </div>
            <div className="chat-footer"><small>{localChatMessages.length ? "Recent conversation context is sent only to your local Ollama service." : "No conversation has started yet."}</small><button type="button" onClick={() => { setLocalChatMessages([]); setAiResult(null); }} disabled={!localChatMessages.length || aiBusy}>Clear local chat</button></div>
            {aiResult && <small className="muted">{aiResult.mode_used} · {aiResult.model} · local Ollama · no cloud fallback</small>}
            <small className="muted">Fortress and Smart only. This uses HTTP to loopback Ollama. Fortress does not yet provide OS-wide process or network isolation on this build.</small>
          </div>
          <div className="model-box" id="document-workspace">
            <div className="section-heading"><div><h2><HardDrive size={18}/> Local file & image tools</h2><p>Only files explicitly selected by you are processed.</p></div><span className="muted">IN-MEMORY</span></div>
            <div className="install-guide" aria-labelledby="media-capability-title">
              <b id="media-capability-title">What this computer can do — and when online AI is needed</b>
              <p><strong>Documents:</strong> UJANI can inspect selected text files, extract text from ordinary PDFs (within the stated limits), search/analyse that text and summarise it with your local Ollama model. Scanned PDFs, complex layouts and very large documents are not fully supported locally.</p>
              <p><strong>Images:</strong> UJANI can read basic image metadata and dimensions. It does not currently perform OCR, describe image contents or answer visual questions.</p>
              <p><strong>Audio and video:</strong> UJANI does not currently transcribe audio, understand speech, identify scenes or summarise video locally.</p>
              <p><strong>Online AI option:</strong> For scanned/complex documents, image understanding, OCR, audio transcription or video analysis, open an online AI service below and upload the file there yourself. UJANI does not upload these files automatically, and its text-only provider gateway cannot transmit media attachments.</p>
              <div className="external-ai-links" aria-label="Open an online AI service">
                <a href="https://chatgpt.com/" target="_blank" rel="noopener noreferrer">Open ChatGPT ↗</a>
                <a href="https://gemini.google.com/" target="_blank" rel="noopener noreferrer">Open Gemini ↗</a>
                <a href="https://claude.ai/" target="_blank" rel="noopener noreferrer">Open Claude ↗</a>
              </div>
              <small>External services have their own privacy, retention and billing terms. Review them before uploading confidential or personal files. Your file stays on this computer unless you choose and upload it to an external service.</small>
            </div>
            <label className="consent-row"><input type="checkbox" checked={translateSummary} onChange={(event) => { setTranslateSummary(event.target.checked); setFileTranslatedSummary(""); }}/> Also translate document summaries into {targetLanguage} using the same local model</label>
            <label className="model-select">Summary translation language
              <select value={targetLanguage} onChange={(event) => { setTargetLanguage(event.target.value); setFileTranslatedSummary(""); }}>
                {["English","Arabic","Hindi","Urdu","French","Spanish","German","Chinese","Japanese","Portuguese","Russian","Bengali","Tamil"].map((language) => <option key={language} value={language}>{language}</option>)}
              </select>
            </label>
            <label className="file-picker">Analyze text file (max 1 MiB; AI summary up to 256 KiB)
              <input type="file" accept=".txt,.md,.csv,.json,.rs,.py,.js,.ts,.html,.xml,.log" onChange={handleTextFile}/>
            </label>
            <label className="file-picker">Extract and summarise PDF locally (max 10 MiB; extracted text up to 256 KiB)
              <input type="file" accept=".pdf,application/pdf" onChange={handlePdfFile} disabled={summaryBusy}/>
            </label>
            <div className="file-picker">
              <b>Analyze a folder using the native folder picker</b>
              <button type="button" className="model-run" onClick={handleFolderSelection} disabled={!isTauri() || folderBusy || (executionMode !== "fortress" && executionMode !== "smart")}>
                {folderBusy ? "Processing selected folder…" : "Choose folder and analyze"}
              </button>
            </div>
            <small className="muted">The native OS dialog grants this one-time selection. UJANI reads only direct child TXT, MD, CSV, JSON, RS, PY, JS, TS, HTML, XML and LOG files: maximum 10 files, 256 KiB each, 1 MiB total. No recursive traversal or persistent folder permission. Summaries use local Ollama only; without it, analysis still works.</small>
            {folderBusy && <><p className="progress" role="status">Processing selected folder locally…</p><button type="button" className="model-run" onClick={cancelFolderImport} disabled={!activeFolderTaskId}>Cancel folder import</button></>}
            {folderError && <p className="error" role="alert">{folderError}</p>}
            {folderNotice && <p className="muted" role="status">{folderNotice}</p>}
            {folderResults.map((item) => <div className="result" key={item.file_name}>
              <div className="result-title">{item.file_name}<span>{item.word_count} words · {item.line_count} lines · {item.size_bytes} bytes</span></div>
              <small>Keywords: {item.top_keywords.join(", ") || "None detected"}</small>
              {item.summary && <p>{item.summary}</p>}
              <small>{item.note}</small>
            </div>)}
            {fileAnalysis && <div className="result"><div className="result-title">Text analysis <span>{fileAnalysis.file_name}</span></div><p>{fileAnalysis.word_count} words · {fileAnalysis.line_count} lines · {fileAnalysis.size_bytes} bytes</p><small>Keywords: {fileAnalysis.top_keywords.join(", ") || "None detected"}</small><p>{fileAnalysis.content_preview}</p></div>}
            {fileAnalysis && fileText && <button className="model-run" onClick={summarizeFile} disabled={summaryBusy || !ollamaStatus?.available || !ollamaModel || (executionMode !== "fortress" && executionMode !== "smart") || new TextEncoder().encode(fileText).length > 256 * 1024}>{summaryBusy ? "Processing sections locally…" : "Run integrated local document pipeline"}</button>}
            {summaryBusy && <button type="button" className="model-run" onClick={cancelDocumentTask} disabled={!activeDocumentTaskId}>Cancel document processing</button>}
            {fileSummary && <div className="result"><div className="result-title">Document pipeline result <span>{ollamaModel}</span></div><p>{fileSummary}</p><small>Text analysis + AI summary completed by local Ollama. {filePipelineMeta || (fileAnalysis ? "Source size: " + fileAnalysis.size_bytes.toLocaleString() + " bytes." : "")} No cloud transfer.</small></div>}
            {fileTranslatedSummary && <div className="result"><div className="result-title">Translated summary <span>{targetLanguage}</span></div><p>{fileTranslatedSummary}</p><small>Second local Ollama step; no browser or cloud provider contacted.</small></div>}
            <label className="file-picker">Inspect image metadata only (max 20 MiB)
              <input type="file" accept=".png,.jpg,.jpeg,.gif,.webp,.bmp" onChange={handleImageFile}/>
            </label>
            {imageInfo && <div className="result"><div className="result-title">Image information <span>{imageInfo.file_name}</span></div><p>{imageInfo.description}</p></div>}
            {fileError && <p className="error" role="alert">{fileError}</p>}
            <small className="muted">Image inspection reads basic headers only. It does not attach screenshots to chat, perform OCR, or send images to an AI model.</small>
          </div>
          {import.meta.env.DEV && <div className="model-box">
            <div className="section-heading"><div><h2><BrainCircuit size={18}/> Translation workspace</h2><p>Choose local AI or a browser translation service.</p></div><span className="muted">USER CONTROL</span></div>
            <label className="file-picker">Text to translate
              <textarea rows={4} value={translationText} onChange={(event) => setTranslationText(event.target.value)} placeholder="Paste text here. For local translation, text stays with the local Ollama service."/>
            </label>
            <label className="model-select">Translate into
              <select value={targetLanguage} onChange={(event) => setTargetLanguage(event.target.value)}>
                {["English","Arabic","Hindi","Urdu","French","Spanish","German","Chinese","Japanese","Portuguese","Russian","Bengali","Tamil"].map((language) => <option key={language} value={language}>{language}</option>)}
              </select>
            </label>
            <button className="model-run" onClick={translateLocally} disabled={!translationText.trim() || translationBusy || !ollamaStatus?.available || !ollamaModel || (executionMode !== "fortress" && executionMode !== "smart")}>{translationBusy ? "Translating on this computer…" : "Translate with local AI"}</button>
            {translationResult && <div className="result"><div className="result-title">Local translation <span>{ollamaModel}</span></div><p>{translationResult}</p><small>Processed through local Ollama on this computer. No browser or cloud translation provider was contacted.</small></div>}
            {translationBusy && <button type="button" className="model-run" onClick={cancelTranslationTask} disabled={!activeTranslationTaskId}>Cancel translation</button>}
            <div className="install-guide">
              <b>Browser translation (manual, optional)</b>
              <p>Open a translation website, then paste the text yourself. UJANI does not automatically send your text or open a page with your content.</p>
              <a href="https://translate.google.com/" target="_blank" rel="noreferrer">Open Google Translate ↗</a>
              <p>Browser-based translation requires internet access and the provider may process the text. Review its privacy terms before pasting sensitive information.</p>
            </div>
          </div>}
          <div className="model-box" id="online-ai-workspace">
            <div className="section-heading"><div><h2><BrainCircuit size={18}/> Online AI chat — no local model required</h2><p>Bring your own provider, endpoint, model, and API key.</p></div><span className="muted">OPT-IN ONLY</span></div>
            <p className="muted">This sends your prompt to an AI model hosted by your chosen provider over the internet. You do not need to install or run a local model. Choose a preset or enter your own OpenAI-compatible HTTPS endpoint, model ID and API key. Some providers may offer free tiers or promotional credits; availability, limits, billing and data retention are controlled by that provider. UJANI never supplies keys or promises free usage. Each request requires fresh approval. Smart mode only; Fortress is local-only.</p>
            <div className="result cloud-budget-panel">
              <div className="result-title">Local daily cloud safety limit <span>DEVICE-LOCAL</span></div>
              {cloudBudgetStatus ? <p>{cloudBudgetStatus.reserved_tokens.toLocaleString()} tokens reserved today · {cloudBudgetStatus.remaining_tokens.toLocaleString()} remaining of {cloudBudgetStatus.daily_limit_tokens.toLocaleString()}.</p> : <p>Loading this device's cloud quota…</p>}
              <label className="model-select">Daily token limit (10,000–5,000,000)<input type="number" min={10000} max={5000000} step={1000} value={cloudBudgetLimitInput} onChange={(event) => setCloudBudgetLimitInput(event.target.value)}/></label>
              <button className="model-run" onClick={saveCloudBudgetLimit} disabled={!isTauri() || cloudBudgetBusy}>{cloudBudgetBusy ? "Saving local limit…" : "Save daily cloud limit"}</button>
              {cloudBudgetError && <p className="error" role="alert">{cloudBudgetError}</p>}
              <small className="muted">UJANI reserves a conservative UTF-8 byte-length estimate plus the maximum completion allowance before sending; this is not an exact tokenizer count. When the provider reports actual token usage, UJANI reconciles the estimate to that count. Requests that may have reached the provider remain conservatively counted when usage is unavailable.</small>
            </div>
            <label className="model-select">Provider preset<select value={cloudProviderPreset} onChange={(event) => {
              const preset = CLOUD_PROVIDER_PRESETS.find((item) => item.id === event.target.value);
              setCloudProviderPreset(event.target.value);
              if (preset) { setCloudEndpoint(preset.endpoint); setCloudModel(preset.model); }
              setCloudConsent(false); setCloudConsentSnapshot("");
            }}>{CLOUD_PROVIDER_PRESETS.map((preset) => <option key={preset.id} value={preset.id}>{preset.label}</option>)}</select></label>
            <label className="model-select">API endpoint<input type="url" value={cloudEndpoint} onChange={(event) => { setCloudEndpoint(event.target.value); setCloudProviderPreset("custom"); }} placeholder="https://api.example.com/v1/chat/completions"/></label>
            <label className="model-select">Model name<input value={cloudModel} onChange={(event) => { setCloudModel(event.target.value); setCloudConsent(false); setCloudConsentSnapshot(""); }} maxLength={128} placeholder="Provider model identifier"/></label>
            <label className="model-select">Token parameter<select value={cloudTokenParameter} onChange={(event) => { setCloudTokenParameter(event.target.value); setCloudConsent(false); setCloudConsentSnapshot(""); }}><option value="auto">Automatic (recognised model families)</option><option value="max_tokens">max_tokens (standard models)</option><option value="max_completion_tokens">max_completion_tokens (reasoning / compatible deployments)</option></select></label>
            <small className="muted">Automatic mode uses a larger token budget for recognised reasoning models, including on custom endpoints. For provider-specific deployment aliases, choose the compatible field explicitly. Provider support varies.</small>
            <label className="model-select">Data classification
              <select value={cloudDataClassification} onChange={(event) => { setCloudDataClassification(event.target.value); setCloudConsent(false); setCloudConsentSnapshot(""); }}>
                <option value="unclassified">Choose classification…</option>
                <option value="public">Public / non-sensitive</option>
                <option value="internal">Internal / ordinary work</option>
                <option value="confidential">Confidential / sensitive personal or business data</option>
                <option value="restricted">Restricted / secrets or regulated data</option>
              </select>
            </label>
            <small className="muted">This is your explicit declaration, not an automatic content scan. The generic cloud gateway permits only Public or Internal data after fresh approval. Confidential and Restricted data are blocked; use a local route instead.</small>
            <label className="model-select">Provider API key (not saved)<input type="password" autoComplete="off" value={cloudApiKey} onChange={(event) => { setCloudApiKey(event.target.value); setCloudConsent(false); setCloudConsentSnapshot(""); }} placeholder="Paste your own API key"/></label>
            {localCapacityFallbackNotice && <p className="notice" role="status">{localCapacityFallbackNotice}</p>}
            <label className="consent-row"><input type="checkbox" checked={cloudConsent} onChange={(event) => { const checked = event.target.checked; setCloudConsent(checked); setCloudConsentSnapshot(checked ? cloudApprovalSnapshot : ""); }}/> I approve sending this exact conversation, with my selected {cloudDataClassification} classification, to this exact endpoint and model for this task only.</label>
            <small className="muted">Provider terms, data retention and billing apply. Do not send passwords, private keys or sensitive personal data. The key is not written to UJANI history or configuration; it is held temporarily for the request and cleared from the input afterward. JavaScript memory cannot be guaranteed to be securely erased.</small>
            <button className="model-run" onClick={runCloudAi} disabled={!isTauri() || !request.trim() || !["public", "internal"].includes(cloudDataClassification) || !cloudConsent || cloudConsentSnapshot !== cloudApprovalSnapshot || !cloudApiKey.trim() || cloudBusy || executionMode !== "smart"}>{cloudBusy ? "Sending approved cloud request…" : "Run this prompt with my cloud provider"} <Send size={15}/></button>
            {cloudBusy && <><p className="progress" role="status">{taskProgress?.task_id === activeCloudTaskId ? taskProgress.message + " " + taskProgress.progress_percent + "%" : "Cloud request running…"}</p><button className="model-run" onClick={cancelCloudAi}>Cancel cloud request</button></>}
            {cloudError && <p className="error" role="alert">{cloudError}</p>}
            <div className="chat-thread cloud-thread" aria-live="polite">
              {cloudChatMessages.length === 0 ? <p className="chat-empty">Your online conversation will appear here. Each new message includes recent turns and requires fresh approval before it is sent.</p> : cloudChatMessages.map((message, index) => <div className={`chat-message ${message.role}`} key={index}><b>{message.role === "user" ? "You" : cloudModel || "Online AI"}</b><ChatMessageContent content={message.content} /></div>)}
            </div>
            <div className="chat-footer"><small>{cloudChatMessages.length ? "Recent conversation context is sent to your selected provider after each approval." : "No online conversation has started."}</small><button type="button" onClick={() => { setCloudChatMessages([]); setCloudResult(""); }} disabled={!cloudChatMessages.length || cloudBusy}>Clear online chat</button></div>
            {cloudResult && <small className="muted">Last response received from {cloudModel}. Online chat is not automatically saved to UJANI history.</small>}
          </div>
          <div className="model-box">
            <div className="section-heading"><div><h2><BrainCircuit size={18}/> Local model adapter</h2><p>Runtime discovery and typed adapter proof-of-concept</p></div><span className="muted">NO CLOUD</span></div>
            <label className="model-select">Model selection<select value={selectedModel} onChange={(event) => { setSelectedModel(event.target.value); setModelResult(null); setModelError(""); }}><option value="auto">Automatic (currently resolves to the only registered local mock)</option>{models.map((model) => <option key={model.id} value={model.id}>{model.name}</option>)}</select></label>
            {models.map((model) => <div className="model-status" key={model.id}><span className={model.available ? "dot online" : "dot"}/><div><b>{model.name}</b><small>{model.status} · {model.required_capabilities.join(", ")} required · {model.is_mock ? "MOCK — not a real model" : "Local model"}</small></div></div>)}
            {modelError && <p className="error" role="alert">{modelError}</p>}
            <button className="model-run" onClick={runModel} disabled={!request.trim() || modelBusy || (!!selected && !selected.available)}>{modelBusy ? "Running locally…" : "Run selected local adapter"} <Send size={15}/></button>
            {modelBusy && <p className="progress" role="status">Local adapter running. No network request is made.</p>}
            {modelResult && <div className="result"><div className="result-title"><CheckCircle2 size={17}/> {modelResult.is_mock ? "Mock adapter result" : "Model result"} <span>{modelResult.execution}</span></div><p>{modelResult.output}</p><small>{modelResult.model_name} · {modelResult.model_id} · {modelResult.is_mock ? "No AI inference occurred" : "Local inference"}</small></div>}
          </div>
        </div>
        <div className="side-panel"><h3>Execution principles</h3><div className="principle"><CheckCircle2/><div><b>Local by default</b><small>Local requests stay on this device; online transfers require task approval.</small></div></div><div className="principle"><ShieldCheck/><div><b>Permission first</b><small>No shell commands or hidden device sharing.</small></div></div><div className="principle"><CircleHelp/><div><b>Honest capability status</b><small>The bundled adapter is a mock, not a language model.</small></div></div>
          <div className="history" id="activity-panel" tabIndex={-1} role="region" aria-labelledby="recent-tasks-title"><h3 id="recent-tasks-title">Browser demo task previews</h3><p>These temporary word-count previews are not AI chat history. Completed local AI tasks appear in Saved task history below only when optional history recording is enabled.</p>{history.length ? history.map((item, index) => <button key={index} onClick={() => setRequest(item)}>{item}</button>) : <small>No browser demo previews in this session.</small>}<button className="activity-history-link" onClick={() => { const target = document.getElementById("saved-task-history"); target?.scrollIntoView({ behavior: "smooth", block: "start" }); target?.focus({ preventScroll: true }); void refreshPersistentHistory(); }}>View saved task history</button></div>
          <div className="history receipt-history">
            <h3>Privacy & execution receipts</h3>
            <p>Metadata-only receipts cover local chat, the fixed document workflow, selected documents/PDFs, local translation, selected-folder import and approved cloud chat. Model downloads are not receipt-backed yet. Prompts and outputs are never stored in this ledger.</p>
            <p>Network evidence is labelled measured, inferred or unknown. Configured adapter destinations may be inferred; transfer byte counts remain “Not measured” unless a trusted counter actually measured them. This is not full-system network monitoring.</p>
            <div className="history-actions">
              <button onClick={refreshExecutionReceipts} disabled={!isTauri() || receiptBusy}>{receiptBusy ? "Verifying…" : "Verify & refresh receipts"}</button>
              <button onClick={exportExecutionReceipts} disabled={!executionReceipts.length || receiptBusy || !receiptLedgerStatus?.valid}>Export receipts JSON</button>
            </div>
            {receiptLedgerStatus && <small>Ledger: {receiptLedgerStatus.valid ? "Integrity verified" : "Integrity check failed"} · {receiptLedgerStatus.entries} entries · Head SHA-256: {receiptLedgerStatus.head_sha256.slice(0, 16)}…</small>}
            {receiptError && <p className="error" role="alert">{receiptError}</p>}
            {executionReceipts.slice(0, 10).map(({ receipt, record_hash }) => <div className="saved-history-item" key={receipt.task_id + record_hash}>
              <b>{receipt.operation_id} · {receipt.task_id}</b>
              <small>{receipt.location} · {receipt.adapter_id} v{receipt.adapter_version} · {receipt.model_id || "No model recorded"}</small>
              <small>{new Date(receipt.started_at_unix_ms).toLocaleString()} · {Math.max(0, receipt.completed_at_unix_ms - receipt.started_at_unix_ms)} ms</small>
              <details className="saved-history-output"><summary>View provenance hashes</summary>
                <small>Input SHA-256: {receipt.input_sha256}</small>
                <small>Output SHA-256: {receipt.output_sha256}</small>
                <small>Ledger record SHA-256: {record_hash}</small>
                <small>Approval reference: {receipt.user_approval_id || "Not required for this local task"}</small>
                <small>Network evidence: {(receipt.network_activity?.observation || "unknown").toUpperCase()}</small>
                <small>Destinations: {receipt.network_activity?.destinations?.join(", ") || "Unknown / not observed"}</small>
                <small>Bytes sent: {receipt.network_activity?.bytes_sent == null ? "Not measured" : receipt.network_activity.bytes_sent.toLocaleString()}</small>
                <small>Bytes received: {receipt.network_activity?.bytes_received == null ? "Not measured" : receipt.network_activity.bytes_received.toLocaleString()}</small>
              </details>
            </div>)}
            {!executionReceipts.length && !receiptError && <small>No execution receipts recorded yet. Run a supported AI task, then refresh this panel.</small>}
            <small>The ledger is hash-chained and tamper-evident, not digitally signed or independently anchored. A local administrator with database access may still replace the entire store.</small>
          </div>
          <div className="history persistent-history" id="saved-task-history" tabIndex={-1}>
            <h3>Saved task history</h3>
            <p>Optional local history. Saved prompts and outputs are encrypted on this device using AES-256-GCM with a key held in the operating-system credential vault.</p>
            {historySettings && <label className="consent-row"><input type="checkbox" checked={historySettings.enabled} disabled={historyBusy} onChange={(event) => togglePersistentHistory(event.target.checked)}/> Save future task prompts and results on this device</label>}
            <small>Retention: {historySettings?.retention_days ?? 30} days · Maximum: {historySettings?.max_entries ?? 100} entries. Recording is off by default.</small>
            <div className="history-actions"><button onClick={refreshPersistentHistory} disabled={historyBusy}>{historyBusy ? "Refreshing…" : "Refresh"}</button><button onClick={exportPersistentHistory} disabled={!persistentHistory.length || historyBusy}>Export JSON</button><button onClick={clearPersistentHistory} disabled={!persistentHistory.length || historyBusy}>Delete all</button></div>
            {historyError && <p className="error" role="alert">{historyError}</p>}
            {persistentHistory.length ? persistentHistory.map((entry) => <div className="saved-history-item" key={entry.id}>
              <button className="saved-history-prompt" onClick={() => setRequest(entry.prompt)} title="Reuse saved prompt">{entry.prompt}</button>
              <small>{entry.kind} · {entry.mode} · {new Date(entry.created_at * 1000).toLocaleString()}</small>
              <details className="saved-history-output"><summary>View saved result</summary><p>{entry.output}</p><small>Model: {entry.model || "Not recorded"}</small></details>
              <button className="history-delete" onClick={() => deletePersistentHistory(entry.id)} aria-label={"Delete history entry " + entry.id}>Delete</button>
            </div>) : <small>No saved tasks yet.</small>}
            <small>Deletion removes entries from the app database but is not a forensic secure-erase guarantee. Prompt/output fields are encrypted; metadata remains visible.</small>
          </div>
        </div>
      </div>
      <section className="model-box help-support" id="help-support" tabIndex={-1} aria-labelledby="help-support-title">
        <div className="section-heading"><div><h2 id="help-support-title"><CircleHelp size={18}/> Help &amp; support</h2><p>Quick answers for getting started and using UJANI safely.</p></div><span className="muted">AVAILABLE OFFLINE</span></div>
        <div className="help-support-grid">
          <article><h3>1. Get started locally</h3><ol><li>Install Ollama separately using its official installer.</li><li>Keep its API bound to this device (normally 127.0.0.1:11434).</li><li>Install a compatible model yourself and refresh the local model list.</li><li>Select an installed model explicitly. UJANI should not silently download or switch models.</li></ol></article>
          <article><h3>2. Keep control of your data</h3><ul><li>Local-first is the default.</li><li>Online AI sends the approved prompt to the provider you select; review endpoint, model and data classification first.</li><li>Each online request needs fresh task approval. Do not send secrets or restricted data.</li><li>Declining cloud assistance must not trigger a hidden fallback.</li></ul></article>
          <article><h3>3. If something is slow or stuck</h3><ol><li>Allow a bounded operation a moment to finish, then use its Cancel control.</li><li>If the screen remains unresponsive, note the app version, OS version, task type and approximate time.</li><li>Report only redacted errors. Never include prompts, documents, credentials or private file paths.</li></ol></article>
          <article><h3>4. Know the current limits</h3><ul><li>This is a pre-alpha / controlled-preview application.</li><li>Scanned-PDF OCR and general image understanding are not available.</li><li>PDF extraction stays unavailable or unknown until platform isolation is verified.</li><li>The bundled local mock adapter is not real AI inference.</li></ul></article>
        </div>
        <p className="help-support-note">History is optional and off by default. Enabling it stores prompt/result content encrypted on this device; metadata remains visible. Fortress is intended to be local-only, but its name is not proof of OS-enforced isolation.</p>
        <div className="help-support-actions"><button type="button" className="first-run-reopen" onClick={showFirstRunGuideAgain}>Show Quick Start again</button><a href="https://github.com/asifshadab33/UJANI-PUBLIC-AI-/blob/main/docs/USER-HELP-AND-SUPPORT.md" target="_blank" rel="noopener noreferrer">Read the full Help &amp; Support guide ↗</a><a href="https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues" target="_blank" rel="noopener noreferrer">Report a problem ↗</a><a href="https://github.com/asifshadab33/UJANI-PUBLIC-AI-/blob/main/SECURITY.md" target="_blank" rel="noopener noreferrer">Report a security concern ↗</a></div>
      </section>
      <footer>UJANI Public AI · Open source · Early prototype / pre-alpha <span>Local intelligence first.</span></footer>
    </section>
  </main>;
}
