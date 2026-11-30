export const APP_DISPLAY_NAME = "DMM Game Player (Native)";

export function buildWindowTitle(
  currentPage: string | null,
  activeService: string | null,
): string {
  const page = currentPage?.trim();
  const service = activeService?.trim();
  return page && service ? `${page} | ${service}` : APP_DISPLAY_NAME;
}
