import { type View, viewAround, zoomedView } from "./graphView";
import { type Body, type Link, type Point, moveBodies, restingBodies } from "./physics";

const frameLength = 1000 / 60;
const unfoldingTime = 2600;
const dragHeat = 0.6;
const warming = 0.06;
const cooling = 0.014;
const settledHeat = 0.004;
const clickDistance = 4;

function easeOut(progress: number): number {
  return 1 - (1 - progress) ** 4;
}

function closeIn(speed: number, frames: number): number {
  return 1 - (1 - speed) ** frames;
}

export class GraphMotion {
  readonly #svg: SVGSVGElement;
  readonly #links: Link[];
  readonly #bodies: Map<number, Body>;
  readonly #rest: Map<number, Point>;
  readonly #listeners = new AbortController();
  readonly #isCalm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  readonly #resizes: ResizeObserver;
  #view: View;
  #aim: View;
  #heat = 0;
  #unfolded = 0;
  #isFitted = true;
  #held: Body | undefined;
  #pointer: Point = { x: 0, y: 0 };
  #isPanning = false;
  #travelled = 0;
  #request = 0;
  #lastTime = 0;

  constructor(
    svg: SVGSVGElement,
    nodes: { id: number; group: number }[],
    links: Link[],
  ) {
    this.#svg = svg;
    this.#links = links;
    this.#bodies = restingBodies(nodes, links);
    this.#rest = new Map(
      [...this.#bodies].map(([id, { x, y }]) => [id, { x, y }] as const),
    );
    this.#aim = this.#fittingView();
    this.#view = this.#aim;
    this.#unfold(this.#isCalm ? unfoldingTime : 0);
    this.#draw();
    this.#resizes = new ResizeObserver(() => {
      if (this.#isFitted) {
        this.#aim = this.#fittingView();
        this.#view = this.#aim;
      }
      this.#wake();
    });
    this.#resizes.observe(svg);
    this.#listen();
  }

  stop() {
    cancelAnimationFrame(this.#request);
    this.#resizes.disconnect();
    this.#listeners.abort();
  }

  zoomBy(factor: number) {
    const { width, height } = this.#svg.getBoundingClientRect();
    this.#zoomAround({ x: width / 2, y: height / 2 }, factor);
  }

  fit() {
    this.#isFitted = true;
    this.#aim = this.#fittingView();
    this.#wake();
  }

  #listen() {
    const { signal } = this.#listeners;
    const on = <Name extends keyof SVGSVGElementEventMap>(
      name: Name,
      act: (event: SVGSVGElementEventMap[Name]) => void,
      options: AddEventListenerOptions = {},
    ) => {
      this.#svg.addEventListener(name, act, { ...options, signal });
    };
    const release = () => {
      this.#release();
    };
    on("pointerdown", (event) => {
      this.#grab(event);
    });
    on("pointermove", (event) => {
      this.#drag(event);
    });
    on("pointerup", release);
    on("pointercancel", release);
    on(
      "wheel",
      (event) => {
        this.#wheel(event);
      },
      { passive: false },
    );
    on("dragstart", (event) => {
      event.preventDefault();
    });
    on(
      "click",
      (event) => {
        if (this.#travelled > clickDistance) {
          event.preventDefault();
          event.stopPropagation();
        }
        this.#travelled = 0;
      },
      { capture: true },
    );
  }

  #grab(event: PointerEvent) {
    if (event.button !== 0 || !(event.target instanceof Element)) {
      return;
    }
    const node = event.target.closest(".node");
    this.#travelled = 0;
    this.#held = this.#bodies.get(Number(node?.id));
    this.#isPanning = !this.#held;
    (node ?? this.#svg).setPointerCapture(event.pointerId);
  }

  #drag(event: PointerEvent) {
    if (!this.#held && !this.#isPanning) {
      return;
    }
    this.#travelled += Math.hypot(event.movementX, event.movementY);
    if (this.#travelled <= clickDistance) {
      return;
    }
    if (this.#held) {
      const { left, top } = this.#svg.getBoundingClientRect();
      this.#pointer = { x: event.clientX - left, y: event.clientY - top };
      this.#held.isHeld = true;
      this.#unfolded = unfoldingTime;
    } else {
      this.#isFitted = false;
      this.#aim = {
        ...this.#aim,
        x: this.#aim.x + event.movementX,
        y: this.#aim.y + event.movementY,
      };
    }
    this.#wake();
  }

  #release() {
    if (this.#held) {
      this.#held.isHeld = false;
    }
    this.#held = undefined;
    this.#isPanning = false;
  }

  #wheel(event: WheelEvent) {
    event.preventDefault();
    const { left, top } = this.#svg.getBoundingClientRect();
    const pixels = event.deltaMode === WheelEvent.DOM_DELTA_LINE ? 33 : 1;
    const speed = event.ctrlKey ? 0.01 : 0.0015;
    this.#zoomAround(
      { x: event.clientX - left, y: event.clientY - top },
      Math.exp(-event.deltaY * pixels * speed),
    );
  }

  #zoomAround(point: Point, factor: number) {
    this.#isFitted = false;
    this.#aim = zoomedView(this.#aim, point, factor);
    this.#wake();
  }

  #fittingView(): View {
    const isUnfolding = this.#unfolded < unfoldingTime;
    const points = isUnfolding ? this.#rest : this.#bodies;
    return viewAround([...points.values()], this.#svg.getBoundingClientRect());
  }

  #unfold(time: number) {
    this.#unfolded = Math.min(this.#unfolded + time, unfoldingTime);
    const { width, height } = this.#svg.getBoundingClientRect();
    const centre = {
      x: (width / 2 - this.#aim.x) / this.#aim.zoom,
      y: (height / 2 - this.#aim.y) / this.#aim.zoom,
    };
    const spread = easeOut(this.#unfolded / unfoldingTime);
    for (const [id, rest] of this.#rest) {
      const body = this.#bodies.get(id);
      if (body) {
        body.x = centre.x + (rest.x - centre.x) * spread;
        body.y = centre.y + (rest.y - centre.y) * spread;
      }
    }
  }

  #rearrange(frames: number) {
    const isDragging = this.#held?.isHeld === true;
    this.#heat +=
      ((isDragging ? dragHeat : 0) - this.#heat) *
      closeIn(isDragging ? warming : cooling, frames);
    if (this.#held && isDragging) {
      const { x, y, zoom } = this.#view;
      const reach = closeIn(0.3, frames);
      this.#held.x += ((this.#pointer.x - x) / zoom - this.#held.x) * reach;
      this.#held.y += ((this.#pointer.y - y) / zoom - this.#held.y) * reach;
    }
    moveBodies(this.#bodies, this.#links, this.#heat, frames);
  }

  #moveView(frames: number): boolean {
    const share = this.#isCalm ? 1 : closeIn(0.2, frames);
    const { x, y, zoom } = this.#view;
    const [left, up] = [this.#aim.x - x, this.#aim.y - y];
    this.#view = {
      x: x + left * share,
      y: y + up * share,
      zoom: zoom + (this.#aim.zoom - zoom) * share,
    };
    return Math.hypot(left, up) > 0.1 || Math.abs(this.#aim.zoom - zoom) > 0.001;
  }

  #wake() {
    if (this.#request === 0) {
      this.#lastTime = performance.now();
      this.#request = requestAnimationFrame((time) => {
        this.#tick(time);
      });
    }
  }

  #tick(time: number) {
    const elapsed = Math.max(time - this.#lastTime, 0);
    this.#lastTime = time;
    const frames = Math.min(elapsed / frameLength, 2);
    const isViewMoving = this.#moveView(frames);
    const isUnfolding = this.#unfolded < unfoldingTime;
    if (isUnfolding) {
      this.#unfold(elapsed);
    } else {
      this.#rearrange(frames);
    }
    this.#draw();
    const isMoving =
      isUnfolding ||
      isViewMoving ||
      this.#held?.isHeld === true ||
      this.#heat > settledHeat;
    this.#request = isMoving
      ? requestAnimationFrame((next) => {
          this.#tick(next);
        })
      : 0;
  }

  #draw() {
    const { x, y, zoom } = this.#view;
    this.#svg.style.setProperty("--zoom", String(zoom));
    this.#svg
      .querySelector("[data-view]")
      ?.setAttribute("transform", `translate(${x} ${y}) scale(${zoom})`);
    for (const node of this.#svg.querySelectorAll(".node")) {
      const body = this.#bodies.get(Number(node.id));
      node.setAttribute("transform", `translate(${body?.x ?? 0} ${body?.y ?? 0})`);
    }
    const lines = this.#svg.querySelectorAll("line");
    for (const [index, [from, to]] of this.#links.entries()) {
      const start = this.#bodies.get(from);
      const end = this.#bodies.get(to);
      const line = lines[index];
      line?.setAttribute("x1", String(start?.x ?? 0));
      line?.setAttribute("y1", String(start?.y ?? 0));
      line?.setAttribute("x2", String(end?.x ?? 0));
      line?.setAttribute("y2", String(end?.y ?? 0));
    }
  }
}
