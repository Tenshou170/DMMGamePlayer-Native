/**
 * Attention-required dialogs stack in the order they were opened.
 *
 * Backdrops register when mounted, so the latest dialog is always in front regardless of its
 * component type or position in the page markup.
 *
 * The base is above the context menu and app chrome; later dialogs get a higher layer.
 */

const MODAL_BASE = 1000;
const MODAL_STEP = 10;

type ModalEntry = { id: string; token: number };
let stack = $state<ModalEntry[]>([]);
let nextToken = 0;

/** Register a dialog for as long as it is mounted; the cleanup runs on unmount. */
export function registerModal(id: string): () => void {
  const token = ++nextToken;
  stack.push({ id, token });
  return () => {
    const index = stack.findIndex((entry) => entry.token === token);
    if (index >= 0) stack.splice(index, 1);
  };
}

export function modalLayer(_node: HTMLElement, id: string) {
  const unregister = registerModal(id);
  return { destroy: unregister };
}

/** The dialog currently in front, or `null` when nothing is open. */
export function topModalId(): string | null {
  return stack.at(-1)?.id ?? null;
}

/** z-index for `id`; reads the stack, so the caller re-renders when the order changes. */
export function modalZ(id: string): number {
  const index = stack.findLastIndex((entry) => entry.id === id);
  return MODAL_BASE + (index < 0 ? stack.length : index) * MODAL_STEP;
}
