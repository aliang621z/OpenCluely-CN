import { getCurrentWindow, LogicalSize } from '@tauri-apps/api/window';
import { isInteractiveDragTarget } from './drag';

export type ResizeDirection =
  | 'East'
  | 'North'
  | 'NorthEast'
  | 'NorthWest'
  | 'South'
  | 'SouthEast'
  | 'SouthWest'
  | 'West';

/**
 * The native borderless window only exposes a ~5 physical-pixel resize rim.
 * AnswerDeck adds its own forgiving resize rim in CSS pixels. Keep the top rim
 * thin because the title bar drag gesture lives there; the sides, bottom and
 * corners are much larger.
 */
export const ANSWER_RESIZE_EDGE_PX = 32;
export const ANSWER_RESIZE_TOP_EDGE_PX = 8;
export const ANSWER_RESIZE_CORNER_PX = 48;
export const ANSWER_MIN_WIDTH = 520;
export const ANSWER_MIN_HEIGHT = 280;
export const ANSWER_DEFAULT_SIZE = { width: 760, height: 480 } as const;
const STORAGE_KEY = 'opencluely.answer-window-size.v1';
const MAX_STORED_WIDTH = 4096;
const MAX_STORED_HEIGHT = 2560;

const RESIZE_CURSORS: Record<ResizeDirection, string> = {
  North: 'ns-resize',
  South: 'ns-resize',
  East: 'ew-resize',
  West: 'ew-resize',
  NorthEast: 'nesw-resize',
  SouthWest: 'nesw-resize',
  NorthWest: 'nwse-resize',
  SouthEast: 'nwse-resize',
};

export interface WindowSize {
  width: number;
  height: number;
}

/** Classify a pointer position (CSS pixels relative to the window) into a native resize direction. */
export function resizeDirectionAt(
  x: number,
  y: number,
  width: number,
  height: number
): ResizeDirection | null {
  if (!(width > 0 && height > 0) || !Number.isFinite(x) || !Number.isFinite(y)) {
    return null;
  }
  const band = ANSWER_RESIZE_EDGE_PX;
  const top = ANSWER_RESIZE_TOP_EDGE_PX;
  const corner = ANSWER_RESIZE_CORNER_PX;
  const nearLeft = x < band;
  const nearRight = x >= width - band;
  const nearBottom = y >= height - band;

  // Large corner targets (e.g. the bottom-right grip).
  if (x < corner && y < corner) return 'NorthWest';
  if (x >= width - corner && y < corner) return 'NorthEast';
  if (x < corner && y >= height - corner) return 'SouthWest';
  if (x >= width - corner && y >= height - corner) return 'SouthEast';

  if (y < top) return 'North';
  if (nearBottom) {
    if (nearLeft) return 'SouthWest';
    if (nearRight) return 'SouthEast';
    return 'South';
  }
  if (nearLeft) return 'West';
  if (nearRight) return 'East';
  return null;
}

export function resizeCursorFor(direction: ResizeDirection | null): string {
  return direction ? RESIZE_CURSORS[direction] : '';
}

/**
 * Capture-phase pointerdown gate for the custom resize rim. Interactive controls
 * keep priority so buttons/inputs sitting near an edge stay clickable.
 */
export function handleWindowResizePointerDown(
  event: PointerEvent,
  width: number,
  height: number,
  startResize: (direction: ResizeDirection) => void | Promise<void> = (direction) => {
    const pending = getCurrentWindow().startResizeDragging(direction);
    void pending.catch((err) => console.warn('startResizeDragging failed', err));
  }
): boolean {
  if (event.button !== 0) return false;
  if (isInteractiveDragTarget(event.target)) return false;
  const direction = resizeDirectionAt(event.clientX, event.clientY, width, height);
  if (!direction) return false;
  event.preventDefault();
  event.stopPropagation();
  void startResize(direction);
  return true;
}

export function loadStoredWindowSize(): WindowSize | null {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as Partial<WindowSize> | null;
    const width = Number(parsed?.width);
    const height = Number(parsed?.height);
    if (
      !Number.isFinite(width) ||
      !Number.isFinite(height) ||
      width < ANSWER_MIN_WIDTH ||
      height < ANSWER_MIN_HEIGHT ||
      width > MAX_STORED_WIDTH ||
      height > MAX_STORED_HEIGHT
    ) {
      return null;
    }
    return { width: Math.round(width), height: Math.round(height) };
  } catch {
    return null;
  }
}

export function storeWindowSize(size: WindowSize): void {
  try {
    if (size.width >= ANSWER_MIN_WIDTH && size.height >= ANSWER_MIN_HEIGHT) {
      window.localStorage.setItem(
        STORAGE_KEY,
        JSON.stringify({ width: Math.round(size.width), height: Math.round(size.height) })
      );
    }
  } catch {
    // Storage can be unavailable in hardened WebView profiles; resizing still works in-session.
  }
}

/** Restore the last user-chosen size after an app restart (the Rust coordinator preserves it while open). */
export async function restoreStoredWindowSize(): Promise<boolean> {
  const stored = loadStoredWindowSize();
  if (!stored) return false;
  if (
    Math.abs(window.innerWidth - stored.width) < 2 &&
    Math.abs(window.innerHeight - stored.height) < 2
  ) {
    return false;
  }
  try {
    await getCurrentWindow().setSize(new LogicalSize(stored.width, stored.height));
    return true;
  } catch (err) {
    console.warn('restoring answer window size failed', err);
    return false;
  }
}
