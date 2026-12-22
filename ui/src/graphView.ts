import type { Point } from "./physics";

export interface View extends Point {
  zoom: number;
}

const margin = 104;
const zoomLimits = { smallest: 0.2, largest: 5, fitted: 1.4 };

function limitZoom(zoom: number): number {
  return Math.min(Math.max(zoom, zoomLimits.smallest), zoomLimits.largest);
}

export function viewAround(points: Point[], { width, height }: DOMRect): View {
  const xs = points.map(({ x }) => x);
  const ys = points.map(({ y }) => y);
  const [left, right] = [Math.min(...xs), Math.max(...xs)];
  const [top, bottom] = [Math.min(...ys), Math.max(...ys)];
  const zoom = limitZoom(
    Math.min(
      (width - 2 * margin) / Math.max(right - left, 1),
      (height - 2 * margin) / Math.max(bottom - top, 1),
      zoomLimits.fitted,
    ),
  );
  return {
    x: width / 2 - ((left + right) / 2) * zoom,
    y: height / 2 - ((top + bottom) / 2) * zoom,
    zoom,
  };
}

export function zoomedView(view: View, { x, y }: Point, factor: number): View {
  const zoom = limitZoom(view.zoom * factor);
  const change = zoom / view.zoom;
  return {
    x: x - (x - view.x) * change,
    y: y - (y - view.y) * change,
    zoom,
  };
}
