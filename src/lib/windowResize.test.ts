// @vitest-environment jsdom
import { describe, expect, it, vi } from 'vitest';
import {
  ANSWER_RESIZE_CORNER_PX,
  ANSWER_RESIZE_EDGE_PX,
  ANSWER_RESIZE_TOP_EDGE_PX,
  loadStoredWindowSize,
  resizeCursorFor,
  resizeDirectionAt,
  handleWindowResizePointerDown,
  storeWindowSize,
} from './windowResize';

describe('resizeDirectionAt', () => {
  it('covers wide side, bottom and corner bands while leaving the center alone', () => {
    expect(resizeDirectionAt(400, 200, 760, 480)).toBeNull();
    expect(resizeDirectionAt(ANSWER_RESIZE_EDGE_PX - 0.1, 200, 760, 480)).toBe('West');
    expect(resizeDirectionAt(760 - ANSWER_RESIZE_EDGE_PX + 0.1, 200, 760, 480)).toBe('East');
    expect(resizeDirectionAt(400, 480 - ANSWER_RESIZE_EDGE_PX + 0.1, 760, 480)).toBe('South');
    expect(resizeDirectionAt(400, ANSWER_RESIZE_TOP_EDGE_PX - 0.1, 760, 480)).toBe('North');
    expect(resizeDirectionAt(ANSWER_RESIZE_EDGE_PX + 2, 200, 760, 480)).toBeNull();
  });

  it('gives corners a larger square target and maps to diagonal resize directions', () => {
    expect(resizeDirectionAt(ANSWER_RESIZE_CORNER_PX - 1, ANSWER_RESIZE_CORNER_PX - 1, 760, 480)).toBe('NorthWest');
    expect(resizeDirectionAt(760 - ANSWER_RESIZE_CORNER_PX + 1, ANSWER_RESIZE_CORNER_PX - 1, 760, 480)).toBe('NorthEast');
    expect(resizeDirectionAt(ANSWER_RESIZE_CORNER_PX - 1, 480 - ANSWER_RESIZE_CORNER_PX + 1, 760, 480)).toBe('SouthWest');
    expect(resizeDirectionAt(760 - ANSWER_RESIZE_CORNER_PX + 1, 480 - ANSWER_RESIZE_CORNER_PX + 1, 760, 480)).toBe('SouthEast');
    expect(resizeDirectionAt(410, 440, 760, 480)).toBeNull();
  });

  it('is at least 6x the old 5-physical-pixel rim area at 150% scaling (760x480 logical)', () => {
    const count = (width: number, height: number, hit: (x: number, y: number) => boolean) => {
      let area = 0;
      for (let y = 0; y < height; y += 0.5) {
        for (let x = 0; x < width; x += 0.5) if (hit(x, y)) area += 0.25;
      }
      return area;
    };
    const oldRimCss = 5 / 1.5;
    const oldArea = count(760, 480, (x, y) =>
      x < oldRimCss || x >= 760 - oldRimCss || y < oldRimCss || y >= 480 - oldRimCss
    );
    const newArea = count(760, 480, (x, y) => resizeDirectionAt(x, y, 760, 480) !== null);
    expect(newArea / oldArea).toBeGreaterThanOrEqual(6);
  });

  it('maps directions to inherited resize cursors', () => {
    expect(resizeCursorFor('North')).toBe('ns-resize');
    expect(resizeCursorFor('East')).toBe('ew-resize');
    expect(resizeCursorFor('SouthEast')).toBe('nwse-resize');
    expect(resizeCursorFor(null)).toBe('');
  });
});

describe('handleWindowResizePointerDown', () => {
  it('starts resize on a non-interactive edge press and suppresses the click underneath', () => {
    const start = vi.fn();
    const event = new PointerEvent('pointerdown', {
      button: 0,
      bubbles: true,
      cancelable: true,
      clientX: 4,
      clientY: 200,
    });
    Object.defineProperty(event, 'target', { value: document.body });
    expect(handleWindowResizePointerDown(event, 760, 480, start)).toBe(true);
    expect(start).toHaveBeenCalledWith('West');
    expect(event.defaultPrevented).toBe(true);
  });

  it('leaves interactive controls near the edge clickable and ignores right clicks', () => {
    const start = vi.fn();
    const button = document.createElement('button');
    document.body.appendChild(button);
    const event = new PointerEvent('pointerdown', {
      button: 0,
      bubbles: true,
      cancelable: true,
      clientX: 4,
      clientY: 200,
    });
    Object.defineProperty(event, 'target', { value: button });
    expect(handleWindowResizePointerDown(event, 760, 480, start)).toBe(false);
    const right = new PointerEvent('pointerdown', {
      button: 2,
      bubbles: true,
      cancelable: true,
      clientX: 4,
      clientY: 200,
    });
    Object.defineProperty(right, 'target', { value: document.body });
    expect(handleWindowResizePointerDown(right, 760, 480, start)).toBe(false);
    expect(start).not.toHaveBeenCalled();
    button.remove();
  });
});

describe('stored window size', () => {
  it('round-trips a valid size and rejects tiny values', () => {
    window.localStorage.clear();
    storeWindowSize({ width: 940, height: 620 });
    expect(loadStoredWindowSize()).toEqual({ width: 940, height: 620 });
    window.localStorage.setItem('opencluely.answer-window-size.v1', JSON.stringify({ width: 10, height: 10 }));
    expect(loadStoredWindowSize()).toBeNull();
    window.localStorage.clear();
  });
});
