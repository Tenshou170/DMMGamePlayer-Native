import { mount } from "svelte";
import DownloadDock from "../../src/lib/components/DownloadDock.svelte";
import { setLocale } from "../../src/lib/i18n.svelte";
import type { DownloadProgress } from "../../src/lib/types.js";

type TestTask = DownloadProgress & { queued?: boolean };

const task = (
  product_id: string,
  title: string,
  values: Partial<TestTask> = {},
): TestTask => ({
  product_id,
  title,
  current_file: "",
  current_file_index: 1,
  total_files: 4,
  downloaded_bytes: 420,
  total_bytes: 1000,
  percentage: 42,
  speed_mbps: 1.2,
  is_paused: false,
  is_finished: false,
  error: null,
  status: "downloading",
  ...values,
});

setLocale("en");
mount(DownloadDock, {
  target: document.querySelector("#app")!,
  props: {
    downloadTasks: [
      task("game-1", "Test game"),
      task("game-2", "Queued game 2", { queued: true }),
      task("game-3", "Queued game 3", { queued: true }),
    ],
    downloadDockExpanded: true,
    downloadDockHeight: 0,
    downloadQueueOpen: false,
    activeTab: "mygames",
    coverFor: () => null,
    formatBytes: (bytes: number) => `${bytes} bytes`,
    etaLabel: () => null,
    onRetryTask: () => {},
    onLaunchFromTask: () => {},
    onOpenFolderForTask: () => {},
    onPrioritizeTask: () => {},
    onTogglePauseTask: () => {},
    onDismissTask: () => {},
    onCancelTask: () => {},
    onOpenDownloadList: () => {},
  },
});
