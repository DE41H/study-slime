export interface Point {
  x: number;
  y: number;
}

export interface Body extends Point {
  id: string;
  group: string;
  speedX: number;
  speedY: number;
  isHeld: boolean;
}

export type Link = readonly [from: string, to: string];

const linkLength = 48;
const linkPull = 0.2;
const push = 330;
const groupPull = 0.07;
const centrePull = 0.1;
const glide = 0.4;
const settlingSteps = 500;
const goldenAngle = Math.PI * (3 - Math.sqrt(5));

function placeBodies(nodes: { id: string; group: string }[]): Body[] {
  const groups = [...new Set(nodes.map(({ group }) => group))];
  return nodes.map(({ id, group }, index) => {
    const groupAngle = (groups.indexOf(group) / groups.length) * 2 * Math.PI;
    const angle = index * goldenAngle;
    const distance = 12 * Math.sqrt(index + 1);
    return {
      id,
      group,
      x: Math.cos(groupAngle) * 90 + Math.cos(angle) * distance,
      y: Math.sin(groupAngle) * 90 + Math.sin(angle) * distance,
      speedX: 0,
      speedY: 0,
      isHeld: false,
    };
  });
}

function pullLinks(bodies: Map<string, Body>, links: Link[], heat: number) {
  for (const [from, to] of links) {
    const start = bodies.get(from);
    const end = bodies.get(to);
    if (start && end) {
      const x = end.x - start.x;
      const y = end.y - start.y;
      const distance = Math.max(Math.hypot(x, y), 1);
      const pull = ((distance - linkLength) / distance) * linkPull * heat;
      start.speedX += x * pull;
      start.speedY += y * pull;
      end.speedX -= x * pull;
      end.speedY -= y * pull;
    }
  }
}

function pushApart(bodies: Body[], heat: number) {
  for (const [index, body] of bodies.entries()) {
    for (const other of bodies.slice(index + 1)) {
      const x = other.x - body.x;
      const y = other.y - body.y;
      const strength = (push * heat) / Math.max(x * x + y * y, 200);
      body.speedX -= x * strength;
      body.speedY -= y * strength;
      other.speedX += x * strength;
      other.speedY += y * strength;
    }
  }
}

function clumpGroups(bodies: Body[], heat: number) {
  for (const group of new Set(bodies.map((body) => body.group))) {
    const members = bodies.filter((body) => body.group === group);
    const centreX = members.reduce((sum, { x }) => sum + x, 0) / members.length;
    const centreY = members.reduce((sum, { y }) => sum + y, 0) / members.length;
    for (const body of members) {
      body.speedX += ((centreX - body.x) * groupPull - body.x * centrePull) * heat;
      body.speedY += ((centreY - body.y) * groupPull - body.y * centrePull) * heat;
    }
  }
}

export function moveBodies(
  bodies: Map<string, Body>,
  links: Link[],
  heat: number,
  frames: number,
) {
  const all = [...bodies.values()];
  const force = heat * frames;
  pullLinks(bodies, links, force);
  pushApart(all, force);
  clumpGroups(all, force);
  for (const body of all) {
    body.speedX *= glide ** frames;
    body.speedY *= glide ** frames;
    if (!body.isHeld) {
      body.x += body.speedX * frames;
      body.y += body.speedY * frames;
    }
  }
}

export function restingBodies(
  nodes: { id: string; group: string }[],
  links: Link[],
): Map<string, Body> {
  const bodies = new Map(placeBodies(nodes).map((body) => [body.id, body]));
  for (let step = 0; step < settlingSteps; step += 1) {
    moveBodies(bodies, links, 1, 1);
  }
  return bodies;
}
