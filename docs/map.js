// Routes are public catalog identifiers. Only the Rust planner selects a stack.
"use strict";
const { services, tags, roles, designs, pools, examples, version } = window.STACKPACA;
const el = (id) => document.getElementById(id);
const entries = Object.entries,
  keys = Object.keys;
const unique = (items) => [...new Set(items)];
const count = (n, noun, plural = noun + "s") => n + " " + (n === 1 ? noun : plural);
const number = (n) => n.toLocaleString("en-US");
const account = (id) => services[id].parent || id;
const card = (p) =>
  p.card_required === false ? "No card" : p.card_required ? "Card required" : "Check card rules";
const offer = (p) => (p.free ? "Recurring free tier" : p.offer.replaceAll("-", " "));
const nice = (s) =>
  s
    .replaceAll("_", " ")
    .replaceAll("-", " ")
    .replace(/^./, (c) => c.toUpperCase());
const brand = (id) =>
  ({ cloudflare: "Cloudflare", neon: "Neon", aws: "Amazon Web Services", gcp: "Google Cloud" })[id] ||
  services[id].name;
const role = (id) =>
  ({
    web: "Website",
    postgres: "Postgres",
    storage: "Private files",
    auth: "Sign-in",
    api: "HTTP API",
    gpu: "GPU",
    ai: "AI inference",
    extract: "Page extraction",
    live: "Live updates",
    vector: "Vector search",
    flags: "Feature flags",
    workflow: "Job orchestration",
    browser: "Browser sessions",
    sandbox: "Code sandbox",
    cms: "Headless CMS",
    captcha: "Bot protection",
    mqtt: "MQTT",
    sqlite: "SQLite",
    vpn: "Private network",
    pipeline: "Scheduled job",
    redis: "Redis",
    database: "SQL database",
  })[id] || nice(id);
const meter = (id) => {
  const key = id.split(".")[1];
  return (
    {
      worker_requests_day: "Worker requests / day",
      transfer_gb_month: "Transfer / month (GB)",
      cu_hours_month: "Compute / month (CU-h)",
      emails_month: "Emails / month",
      operations_day: "Operations / day",
      emails_day: "Emails / day",
      credits_month: "Credits / month",
      neurons_day: "Neurons / day",
      commands_month: "Commands / month",
      search_sessions_month: "Search sessions / month",
      map_sessions_month: "Map sessions / month",
      minutes_day: "Minutes / day",
      units_month: "Units / month",
      runs_month: "Runs / month",
      steps_day: "Steps / day",
      class_b_month: "Read operations / month",
      storage_mb: "Storage (MB)",
      files_gb: "Stored files (GB)",
      standard_gb_month: "Storage (GB-month)",
      standard_mau: "Monthly active users",
      mau: "Monthly active users",
      max_cpu_ms: "Peak CPU (ms)",
    }[key] ||
    nice(key)
      .replace(/ (day|month)$/, " / $1")
      .replace(/\b(gb|mb|cpu|vcpu|usd|api|ram)\b/g, (s) => s.toUpperCase())
  );
};
const members = (match) => keys(services).filter((id) => match(services[id], id));
const accounts = Object.fromEntries(unique(keys(services).map(account)).map((id) => [id, brand(id)]));
const types = {
  service: ["Services", services, (id) => services[id].name, "Service"],
  role: ["App roles", roles, role, "App role"],
  category: ["Categories", tags, (id) => tags[id], "Category"],
  design: ["Designs", designs, (id) => designs[id].title, "Design"],
  account: ["Account groups", accounts, (id) => accounts[id], "Account group"],
  quota: ["Quotas", pools, meter, "Quota"],
};
const byService = Object.fromEntries(keys(services).map((id) => [id, { role: [], design: [], quota: [] }]));
for (const [owner, ids] of entries(roles)) for (const id of ids) byService[id].role.push(owner);
for (const [owner, d] of entries(designs)) {
  for (const id of unique(d.uses.map(([p]) => p))) byService[id].design.push(owner);
}
for (const [pool, p] of entries(pools)) for (const id of p.services) byService[id].quota.push(pool);

function element(tag, content, cls) {
  const node = document.createElement(tag);
  if (content != null) node.textContent = content;
  if (cls) node.className = cls;
  return node;
}
function link(url, name, cls) {
  const a = element("a", name, cls);
  a.href = url;
  if (url === location.hash) a.setAttribute("aria-current", "page");
  return a;
}
function prices(ids) {
  const p = element("p");
  for (const id of unique(ids)) p.append(link(services[id].pricing, brand(id) + " pricing ↗"));
  return p;
}
function point(type, id, note, title) {
  return { key: type + "/" + id, type, title: title || types[type][2](id), note };
}
function edges(nodes, other) {
  return nodes.map((n) => [n.key, other.key]);
}

// UI shows the same comparisons the CLI made. Only change the chosen scenario.
const ownerOf = Object.fromEntries(
  entries(blueprints).flatMap(([id, project]) => keys(project.variants).map((v) => [v, id])),
);
const labels = {
  cloudflare: "Workers",
  "cloudflare-workers-ai": "Workers AI",
  "cloudflare-queues": "Queues",
  "cloudflare-vectorize": "Vectorize",
  "cloudflare-workflows": "Workflows",
  "cloudflare-browser-run": "Browser Run",
  "firebase-auth": "Firebase Auth",
  neon: "Neon",
  upstash: "Upstash",
  growthbook: "GrowthBook",
  tigris: "Tigris",
  novu: "Novu",
  maptiler: "MapTiler",
  "prisma-postgres": "Prisma Postgres",
};
const short = (id) => labels[id] || brand(id);
const iconNames = { "firebase-auth": "firebase", "prisma-postgres": "prisma" };
const color = {
  cloudflare: "#ff953f",
  supabase: "#48d697",
  neon: "#54eacf",
  upstash: "#3addbb",
  firebase: "#ffba36",
  maptiler: "#6fd8ff",
  novu: "#f38ecd",
  resend: "#eeeeff",
  prisma: "#bad2ff",
};
function icon(id) {
  const ns = "http://www.w3.org/2000/svg",
    svg = document.createElementNS(ns, "svg"),
    use = document.createElementNS(ns, "use");
  svg.setAttribute("class", "icon");
  svg.setAttribute("aria-hidden", "true");
  use.setAttribute("href", "#i-" + id);
  svg.append(use);
  return svg;
}
function mark(id) {
  const logo = iconNames[id] || (id.startsWith("cloudflare-") ? "cloudflare" : id);
  if (color[logo]) {
    const svg = icon(logo);
    svg.style.color = color[logo];
    return svg;
  }
  const text = element("span", short(id)[0], "letter");
  text.setAttribute("aria-hidden", "true");
  return text;
}
for (const e of document.querySelectorAll("[data-icon]")) e.prepend(icon(e.dataset.icon));
for (const e of document.querySelectorAll("[data-end]")) e.append(icon(e.dataset.end));

function usage(plan) {
  return entries(plan.demand)
    .map(([key, amount]) => ({
      ...point("quota", key, number(amount) + " of " + number(pools[key].limit)),
      id: key,
      ratio: amount / pools[key].limit,
    }))
    .sort((a, b) => b.ratio - a.ratio);
}
function exampleView(key, load) {
  const mixed = Object.hasOwn(mixIdeas, key);
  const owner = mixed ? key : ownerOf[key],
    project = mixed ? pairedBrief(key) : blueprints[owner],
    plan = examples[key][load - 1];
  const title = key === "neon" ? "Gallery with Neon" : project.title;
  const ids = unique(Object.values(plan.pick));
  const n = unique(ids.map(account)).length;
  const blocked = plan.decision === "blocked";
  const needs = ids.flatMap((id) =>
    entries(plan.pick)
      .filter(([, provider]) => provider === id)
      .map(([r]) => point("role", r, short(id))),
  );
  const products = ids.map((id) =>
    point(
      "service",
      id,
      entries(plan.pick)
        .filter(([, s]) => s === id)
        .map(([r]) => role(r))
        .join(" · "),
      short(id),
    ),
  );
  const all = usage(plan);
  const quotas = ids.map((id) => {
    const options = all.filter((q) => pools[q.id].services.includes(id));
    const focus =
      options.find((q) => q.ratio > 1) ||
      options.find((q) => q.id.endsWith(".transfer_gb_month") && owner === "gallery") ||
      options.find((q) => q.id.endsWith("worker_requests_day") && id === "cloudflare") ||
      options.find((q) => q.id.endsWith("runs_month") && id === "novu") ||
      options.find((q) => q.id.endsWith("cu_hours_month") && id === "neon") ||
      options[0];
    return focus;
  });
  const lines = entries(plan.pick).map(([r, id]) => ["role/" + r, "service/" + id]);
  ids.forEach((id, i) => lines.push(["service/" + id, quotas[i].key]));
  const details = [];
  const automatic = examples[owner][load - 1];
  const base = key === owner ? examples[key][0] : automatic;
  const changedRoles = entries(plan.pick).filter(([r, id]) => id !== base.pick[r]);
  const changes = changedRoles.map(([r, id]) => role(r) + " · " + short(base.pick[r]) + " → " + short(id));
  for (const [, id] of changedRoles) products.find((p) => p.key === "service/" + id).changed = true;
  const decision = element("div", null, "decision");
  const failed = all.filter((q) => q.ratio > 1);
  const delta = blocked
    ? "Setup stops. " +
      failed.map((q) => short(q.id.split(".")[0]) + " · " + q.title + " (" + q.note + ")").join(" · ")
    : changes.join("   /   ");
  decision.append(element("h2", blocked ? "Setup stops at this load" : "Why this stack"));
  if (mixed)
    decision.append(
      element(
        "p",
        "One combined application. A shared role counts once in this simulation. Check the combined demand for both features before provisioning.",
      ),
    );
  if (changes.length && blocked) decision.append(element("p", changes.join("   /   ")));
  const shared = ids.filter((id) => Object.values(plan.pick).filter((s) => s === id).length > 1);
  const explanation = shared.map(
    (id) =>
      short(id) +
      " covers " +
      products
        .find((p) => p.key === "service/" + id)
        .note.toLowerCase()
        .replaceAll(" · ", ", ") +
      ".",
  );
  if (plan.pick.postgres === "supabase" && plan.pick.storage === "supabase")
    explanation.push("Database responses and downloads draw on the same Supabase transfer allowance.");
  if (plan.pick.browser === "browserless" && key === owner && load > 1)
    explanation.push("At this load, Browser Run would exceed its daily browser minutes.");
  if (!explanation.length && !blocked)
    explanation.push(
      plan.compared === 1
        ? "The required services and card rules leave one modeled combination."
        : "Stackpaca checks shared quotas before favoring options with less setup and fewer accounts.",
    );
  if (explanation.length) decision.append(element("p", explanation.join(" ")));
  if (blocked)
    decision.append(
      element("p", "All compared options hit a limit. Reduce traffic or change providers before building."),
    );
  else
    decision.append(
      element(
        "p",
        "The sample fits the modeled limits. Check actual usage, eligibility and integration details before deploying.",
      ),
    );
  if (plan.excluded.length) {
    const d = element("details");
    d.append(
      element("summary", count(plan.excluded.length, "excluded option")),
      element("p", plan.excluded.join(" · ")),
    );
    decision.append(d);
  }
  details.push(decision);
  const work = element("section", null, "work"),
    list = element("ol");
  work.append(element("h2", "How it works"), list);
  for (const s of project.steps) list.append(element("li", s));
  work.append(element("h3", "Try it locally"), element("p", project.test));
  if (mixed) {
    const related = element("div", null, "parts");
    for (const projectId of key.split("+")) {
      const part = blueprints[projectId],
        fold = element("details"),
        steps = element("ol");
      fold.append(element("summary", part.title + " steps"));
      for (const text of part.steps) steps.append(element("li", text));
      fold.append(steps, element("p", part.test));
      related.append(fold);
    }
    work.append(related);
  }
  details.push(work);
  const d = element("details"),
    meters = element("div", null, "allMeters");
  d.append(element("summary", "All " + all.length + " modeled limits"), meters);
  for (const q of all) {
    const a = link("#" + q.key, null, q.ratio > 1 ? "over" : "");
    a.append(element("span", short(q.id.split(".")[0]) + " · " + q.title), element("strong", q.note));
    meters.append(a);
  }
  d.append(prices(ids));
  details.push(d);
  const prompt = [
    "Use Stackpaca to build a local prototype of " + project.title + ". " + project.intro,
    "Start with an offline comparison. Use start_goal with " +
      JSON.stringify({ goal: plan.goal, no_card: true, load }) +
      ". These are example workloads. Check shared quotas, flags and unknowns. Compare the current result with the sample choices for " +
      entries(plan.pick)
        .map(([r, id]) => r + "=" + id)
        .join(", ") +
      ".",
    blocked
      ? "The selected load was blocked. Explain the bottleneck and propose a change before building. Wait for my decision."
      : "Show how the pieces fit. Then implement a working local slice using fixtures and provider adapters.",
    mixed
      ? "Focus on the combined use case. Count each role once for the sample, then recalculate the shared demand for both features. Use only relevant parts of each brief."
      : "",
    mixed
      ? key
          .split("+")
          .map((id) => blueprints[id].title + " — " + blueprints[id].steps.join(" "))
          .join("\n")
      : "",
    project.steps.map((s, i) => i + 1 + ". " + s).join("\n"),
    "Test locally. " + project.test,
    "Run tests and report what works, what is simulated and which provider terms or quotas still need verification. Ask before accessing accounts, spending, provisioning, sending messages or publishing.",
  ]
    .filter(Boolean)
    .join("\n\n");
  return {
    title,
    description: project.intro,
    kind: project.group + " · No-card plans",
    load,
    key,
    owner,
    mixed,
    blocked,
    details,
    delta,
    summary:
      count(plan.compared, "combination") +
      " · " +
      count(n, "account") +
      (blocked ? " · Over limit" : " · Check usage"),
    columns: [
      ["App needs", needs],
      ["Selected services", products],
      ["Sample usage", unique(quotas)],
    ],
    lines,
    hint: "Simulated traffic · Select any node to trace its connections.",
    prompt,
  };
}

// Show one neighborhood at a time. Paging keeps high-degree nodes legible.
const pageSize = 4;
function serviceView(id, page) {
  const p = services[id],
    related = byService[id];
  const focus = point("service", id, card(p), brand(id));
  focus.selected = true;
  const left = [
    ...related.role.map((r) => point("role", r)),
    ...related.design.map((d) => point("design", d, d)),
    ...p.categories.map((t) => point("category", t)),
  ];
  const right = [
    point("account", account(id), count(members((_, s) => account(s) === account(id)).length, "service")),
    ...related.quota.map((q) =>
      point("quota", q, pools[q].services.length > 1 ? "Shared quota" : "Product quota"),
    ),
  ];
  const slice = (nodes) => {
    const start = Math.min(page, Math.ceil(nodes.length / pageSize) - 1) * pageSize;
    return nodes.slice(start, start + pageSize);
  };
  const shared = related.quota.filter((q) => pools[q].services.length > 1);
  const details = [element("h2", "What to verify")];
  if (shared.length) {
    for (const q of shared) {
      const peers = pools[q].services.filter((s) => s !== id).map(brand);
      details.push(
        element(
          "p",
          meter(q) +
            " is shared with " +
            peers.join(", ") +
            ". Combine their usage before comparing with the limit.",
        ),
      );
    }
  } else if (related.quota.length) {
    details.push(
      element(
        "p",
        "Stackpaca models " +
          count(related.quota.length, "quota") +
          " for this product. Verify actual usage in the intended account.",
      ),
    );
  } else {
    details.push(
      element(
        "p",
        "Stackpaca has no quota model for this entry. Check eligibility, limits and pricing with the provider.",
      ),
    );
  }
  if (p.free && p.free_tier?.length)
    details.push(element("p", "Listed allowance · " + p.free_tier.join(" · ")));
  if (p.verified) details.push(element("p", "Catalog check · " + p.verified));
  details.push(prices([id]));
  return {
    service: true,
    title: p.name,
    kind: "Catalog service · " + id,
    description: offer(p) + " · " + card(p),
    summary: [
      count(related.role.length, "app role"),
      count(related.design.length, "design"),
      count(related.quota.length, "quota"),
    ].join(" · "),
    columns: [
      ["Roles & uses", slice(left)],
      ["Service", [focus]],
      ["Account & limits", slice(right)],
    ],
    lines: [...edges(slice(left), focus), ...edges(slice(right), focus)],
    pages: Math.ceil(Math.max(left.length, right.length) / pageSize),
    details,
    hint: "An account can contain services with separate quotas.",
    prompt:
      "Use Stackpaca to check " +
      p.name +
      " (" +
      id +
      ") for my project. Explain eligibility, shared limits and alternatives. Check the official pricing. Ask before accessing accounts or making changes.",
  };
}

function relatedView(type, id, page) {
  const center = point(type, id);
  const info = types[type][1][id];
  const note = new Map();
  let ids, description, goal;
  if (type === "design") {
    ids = unique(info.uses.map(([p]) => p));
    for (const [p, r] of info.uses) note.set(p, [note.get(p), r].filter(Boolean).join(" · "));
    description = info.flow;
    goal = "evaluate the design " + id;
  } else if (type === "role") {
    ids = info;
    description =
      "Candidates Stackpaca models for this role, before filtering for card requirements or other constraints.";
    goal = "compare recurring free options for the " + id + " role";
  } else if (type === "quota") {
    ids = info.services;
    const owner = id.split(".")[0];
    description =
      "Catalog limit for " +
      brand(owner) +
      " · " +
      number(info.limit) +
      ". " +
      (ids.length > 1
        ? "These services draw from one allowance."
        : "Multiple uses of this product can draw on the same allowance.");
    goal = "explain the quota " + id + " and how my workload would use it";
  } else if (type === "category") {
    ids = members((p) => p.categories.includes(id));
    description =
      "All catalog entries tagged " +
      id +
      ". A category describes a use case. Only a subset of services have a modeled role.";
    goal = "find recurring free options for " + info;
  } else {
    ids = members((_, s) => account(s) === id);
    description =
      "These products share an account in the catalog. Check each product’s plan, region and quota separately.";
    goal = "compare the services under " + info + " for my project";
  }
  center.selected = true;
  center.note = type === "design" ? id : types[type][3];
  const subset = ids.slice(page * pageSize, (page + 1) * pageSize);
  const targets = subset.map((s) => point("service", s, note.get(s) || offer(services[s]), brand(s)));
  const accountsMode = type !== "account";
  const destination = (s) => (accountsMode ? account(s) : services[s].categories[0]);
  const next = unique(subset.map(destination)).map((a) => point(accountsMode ? "account" : "category", a));
  const lines = edges(targets, center);
  for (const s of subset)
    lines.push(["service/" + s, (accountsMode ? "account/" : "category/") + destination(s)]);
  return {
    title: center.title,
    kind: types[type][3] + " · " + id,
    description,
    summary:
      count(ids.length, "catalog entry", "catalog entries") +
      " · " +
      ids.filter((s) => services[s].free).length +
      " with a recurring free tier",
    columns: ids.length
      ? [
          [types[type][3], [center]],
          ["Services", targets],
          [accountsMode ? "Account groups" : "Primary categories", next],
        ]
      : [],
    lines,
    pages: Math.ceil(ids.length / pageSize),
    hint: ids.length
      ? "Select a service to inspect its roles, designs and quotas."
      : "No services are tagged with this category yet.",
    details: type === "quota" ? [element("h2", "Check the provider’s terms"), prices(ids)] : [],
    prompt:
      "Use Stackpaca to " +
      goal +
      ". Check the dependencies, shared limits and likely cost. Stop before making changes.",
  };
}

let view,
  page = 0,
  copyTimer;
const mobile = matchMedia("(max-width:880px)");
function draw() {
  const network = el("network");
  const svg = el("wires");
  svg.replaceChildren();
  if (!svg.clientWidth || !view) return;
  const frame = network.getBoundingClientRect();
  const nodes = new Map(
    [...network.querySelectorAll(".node")].map((n) => [n.dataset.key, n.getBoundingClientRect()]),
  );
  for (const [from, to] of view.lines) {
    let a = nodes.get(from),
      b = nodes.get(to);
    if (b.left < a.left) [a, b] = [b, a];
    const x1 = a.right - frame.left,
      x2 = b.left - frame.left,
      mid = (x1 + x2) / 2;
    const y1 = a.top + a.height / 2 - frame.top,
      y2 = b.top + b.height / 2 - frame.top;
    const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
    path.setAttribute(
      "d",
      "M" + x1 + " " + y1 + " C" + mid + " " + y1 + " " + mid + " " + y2 + " " + x2 + " " + y2,
    );
    path.dataset.edge = from + " " + to;
    svg.append(path);
  }
}
function highlight(key) {
  for (const line of el("wires").children) {
    line.setAttribute("class", key ? (line.dataset.edge.split(" ").includes(key) ? "active" : "quiet") : "");
  }
}
function node(item) {
  const box = item.selected ? element("div") : link("#" + item.key);
  box.className = "node " + item.type + (item.selected ? " selected" : "");
  box.dataset.key = item.key;
  if (item.changed) box.classList.add("changed");
  if (view.service && !item.selected) box.append(element("span", types[item.type][3], "label"));
  const heading = element("strong", item.title);
  if (item.type === "service") heading.prepend(mark(item.key.slice(8)));
  box.append(heading);
  if (item.note) box.append(element("small", item.note));
  if (item.ratio != null) {
    const bar = element("div", null, "meter"),
      fill = element("i");
    fill.style.width = Math.min(100, item.ratio * 100) + "%";
    if (item.ratio > 1) box.classList.add("exceeded");
    bar.append(fill);
    box.append(bar);
  }
  box.onmouseenter = box.onfocus = () => highlight(item.key);
  box.onmouseleave = box.onblur = () => highlight();
  return box;
}
function paginate(step) {
  const btn = element("button", step < 0 ? "Previous" : "Next");
  btn.disabled = page + step < 0 || page + step >= view.pages;
  btn.onclick = () => {
    page += step;
    render();
    const buttons = [...el("hint").querySelectorAll("button")];
    (
      buttons.find((b) => b.textContent === btn.textContent && !b.disabled) ||
      buttons.find((b) => !b.disabled)
    )?.focus({ preventScroll: true });
  };
  return btn;
}
// Projects are searchable by their brief, role and any modeled provider swap.
let filter = "All";
const categories = {
  All: "LayoutGrid",
  "Web apps": "Globe",
  Agents: "Bot",
  Personal: "User",
  Prototypes: "FlaskConical",
};
const blueprintsFor = (project) =>
  unique(keys(project.variants).flatMap((key) => examples[key].flatMap((p) => Object.values(p.pick))));
const index = entries(blueprints).map(([key, project]) => ({
  key,
  project,
  text: [
    project.title,
    project.intro,
    project.group,
    ...blueprintsFor(project).flatMap((id) => [id, short(id), brand(id)]),
    ...keys(examples[key][0].pick),
  ]
    .join(" ")
    .toLowerCase(),
}));
function projectCard(key, project) {
  const a = link("#example/" + key, null, "project");
  const header = element("div", null, "cardHeader"),
    artwork = element("div", null, "art");
  a.style.setProperty("--accent", sprites[project.art][0]);
  artwork.append(pixelArt(project.art));
  const tag = element("span", project.group, "category");
  header.append(artwork, tag, icon("ArrowUpRight"));
  const logos = element("div", null, "tech");
  const ids = unique(Object.values(examples[key][0].pick));
  for (const id of ids) {
    const chip = element("span", short(id));
    chip.prepend(mark(id));
    logos.append(chip);
  }
  a.append(header, element("h3", project.title), element("p", project.intro), logos);
  return a;
}
function filterCards() {
  const terms = el("find").value.toLowerCase().trim().split(/\s+/);
  const matches = index.filter(
    ({ project, text }) =>
      (filter === "All" || filter === project.group) && terms.every((w) => text.includes(w)),
  );
  el("projectCount").textContent = matches.length;
  el("cards").replaceChildren(...matches.map(({ key, project }) => projectCard(key, project)));
  el("empty").hidden = !!matches.length;
  for (const b of el("filters").children) b.setAttribute("aria-pressed", String(filter === b.dataset.group));
}
for (const [name, symbol] of entries(categories)) {
  const b = element("button", name === "All" ? "All projects" : name);
  b.prepend(icon(symbol));
  b.dataset.group = name;
  b.onclick = () => {
    filter = name;
    filterCards();
  };
  el("filters").append(b);
}
el("projectCount").setAttribute("aria-live", "polite");
el("find").oninput = filterCards;
el("clear").onclick = () => {
  filter = "All";
  el("find").value = "";
  filterCards();
  el("find").focus();
};
el("mapCta").append(
  "Explore " + keys(services).length + " services and " + keys(designs).length + " designs",
);
function pairedBrief(key) {
  const [a, b] = key.split("+").map((k) => blueprints[k]);
  return {
    title: a.title + " + " + b.title,
    intro: mixIdeas[key],
    group: "Combined blueprint",
    steps: [
      "Use one small fixture to demonstrate the combined idea. " + mixIdeas[key],
      "Reuse the parts of " +
        a.title +
        " and " +
        b.title +
        " that support this workflow. Keep shared data under the same access rules.",
      "Trace one event from input to output. Check what happens when a dependency fails and measure combined demand before deploying.",
    ],
    test: "Simulate a successful handoff, a failed dependency and a retry. Confirm the final result appears exactly once and stays within the right account.",
  };
}
const mixer = el("mixer"),
  first = el("first"),
  second = el("second");
for (const input of [first, second]) {
  for (const [id, p] of entries(blueprints)) input.add(new Option(p.title, id));
  input.onchange = () => {
    const other = input === first ? second : first;
    if (input.value === other.value) other.value = input.dataset.last;
    updatePair();
  };
}
function updatePair() {
  first.dataset.last = first.value;
  second.dataset.last = second.value;
  const pair = [first.value, second.value].sort().join("+");
  const plan = examples[pair][0],
    providers = unique(Object.values(plan.pick));
  el("idea").textContent = mixIdeas[pair];
  el("pairArt").replaceChildren(
    pixelArt(blueprints[first.value].art),
    icon("Layers"),
    pixelArt(blueprints[second.value].art),
  );
  el("pairStats").textContent =
    count(providers.length, "service") +
    " · " +
    count(unique(providers.map(account)).length, "account") +
    " · " +
    count(plan.compared, "combination") +
    " compared";
  el("pairLink").href = "#example/" + pair;
}
function openMixer(a = "research", b = "memory") {
  first.value = a;
  second.value = a === b ? "research" : b;
  updatePair();
  mixer.showModal();
}
el("browse").onclick = () => openMixer();
el("pairDismiss").onclick = () => mixer.close();
el("pairLink").onclick = () => mixer.close();
el("roll").onclick = () => {
  const pairs = keys(mixIdeas).filter((k) => mixIdeas[k] !== el("idea").textContent);
  [first.value, second.value] = pairs[Math.floor(Math.random() * pairs.length)].split("+");
  updatePair();
};
let last;
el("shuffle").onclick = () => {
  const list = keys(blueprints).filter((k) => last !== k);
  last = list[Math.floor(Math.random() * list.length)];
  location.hash = "example/" + last;
};
filterCards();

const install =
  "Install Stackpaca for this coding agent using\nhttps://raw.githubusercontent.com/aphoristicartist/stackpaca/main/INSTALL.md\nVerify the installation locally. Leave my cloud accounts alone.";
function message(s) {
  clearTimeout(copyTimer);
  el("notice").textContent = s;
  el("notice").hidden = false;
  copyTimer = setTimeout(() => (el("notice").hidden = true), 2400);
}
function action(b, text, symbol) {
  b.replaceChildren(icon(symbol), document.createTextNode(text));
}
function dialog(setup) {
  el("dialogTitle").textContent = setup ? "Get started with Stackpaca" : view.title;
  el("how").textContent = setup
    ? "Paste this into your coding agent. Start a fresh session after setup, then bring it a blueprint."
    : "Paste this into your coding agent with Stackpaca installed. It includes your current selection.";
  el("instructions").value = setup ? install : view.prompt;
  el("instructions").rows = setup ? 5 : 10;
  action(el("take"), setup ? "Copy setup prompt" : "Copy agent prompt", "Copy");
  el("safety").textContent = setup
    ? "Setup uses Git and Rust. It adds a skill and local read-only tools to your agent profile."
    : "The comparisons use sample demand. Your agent should verify capacity and get approval before publishing.";
  el("switchPrompt").hidden = setup && !view;
  el("switchPrompt").textContent = setup ? "Back to project" : "Install Stackpaca";
  el("switchPrompt").onclick = () => dialog(!setup);
  if (!el("handoff").open) el("handoff").showModal();
  el("take").focus();
  el("instructions").scrollTop = 0;
}
el("start").onclick = () => dialog(true);
el("showPrompt").onclick = () => dialog(false);
el("dismiss").onclick = () => el("handoff").close();
for (const dialogBox of document.querySelectorAll("dialog"))
  dialogBox.onclick = (e) => {
    if (e.target === dialogBox) {
      const box = e.target.getBoundingClientRect();
      if (e.clientX < box.left || e.clientX > box.right || e.clientY < box.top || e.clientY > box.bottom)
        e.target.close();
    }
  };
el("take").onclick = async () => {
  try {
    await navigator.clipboard.writeText(el("instructions").value);
    action(el("take"), "Copied", "Check");
  } catch {
    el("instructions").select();
    el("instructions").focus();
    action(el("take"), "Select and copy", "Copy");
  }
};
el("copy").onclick = async () => {
  try {
    await navigator.clipboard.writeText(view.prompt);
    message("Prompt copied");
  } catch {
    el("promptFallback").hidden = false;
    el("prompt").select();
  }
};
el("copy").append(icon("Copy"));
let from = "",
  homeScroll = 0;
function render() {
  const home = !location.hash || location.hash === "#blueprints";
  el("home").hidden = !home;
  el("explorer").hidden = home;
  for (const [key, current] of [
    ["homeLink", home],
    ["mapLink", !home],
  ]) {
    if (current) el(key).setAttribute("aria-current", "page");
    else el(key).removeAttribute("aria-current");
  }
  if (home) {
    document.title = "Stackpaca · Build on free tiers";
    view = null;
    return;
  }
  let [, type, id] = location.hash.match(/^#([^/]+)\/(.+)$/) || [];
  if (type === "example" || !Object.hasOwn(types, type) || !Object.hasOwn(types[type][1], id)) {
    const [, key, load] = location.hash.match(/^#example\/([a-z+-]+)(?:\/([123]))?$/) || [];
    view = exampleView(Object.hasOwn(examples, key) ? key : "gallery", Number(load || 1));
    from = location.hash.startsWith("#example/") ? location.hash : "#example/gallery";
  } else {
    view = type === "service" ? serviceView(id, page) : relatedView(type, id, page);
  }
  document.title = view.title + " · Stackpaca";
  for (const k of ["kind", "title", "description", "summary", "hint"]) el(k).textContent = view[k];
  const back = el("back"),
    next = el("next");
  back.href = !view.owner && from ? from : "#blueprints";
  action(back, back.hash === "#blueprints" ? "All blueprints" : "Back to blueprint", "ArrowLeft");
  next.hidden = !view.owner;
  const options = el("examples");
  options.hidden = !view.owner;
  options.replaceChildren();
  if (view.owner) {
    const projects = view.mixed ? keys(mixIdeas) : keys(blueprints);
    next.href = "#example/" + projects[(projects.indexOf(view.owner) + 1) % projects.length];
    next.replaceChildren(view.mixed ? "Next pairing" : "Next blueprint", icon("ArrowRight"));
    const label = element("strong", view.mixed ? "Open separately" : "Remix");
    label.prepend(icon("SlidersHorizontal"));
    options.append(label);
    const variants = view.mixed
      ? view.key.split("+").map((k) => [k, blueprints[k].title])
      : entries(blueprints[view.owner].variants);
    for (const [key, name] of variants) {
      const a = link("#example/" + key + (view.load > 1 ? "/" + view.load : ""), name);
      if (key === view.key) a.setAttribute("aria-current", "true");
      options.append(a);
    }
    const combine = element("button");
    action(combine, view.mixed ? "Change pair" : "Combine", "Layers");
    combine.onclick = () => openMixer(...view.owner.split("+"));
    options.append(combine);
  }
  el("showPrompt").lastChild.textContent = view.blocked
    ? "Review with AI"
    : view.owner
      ? "Build with AI"
      : "View prompt";
  el("delta").hidden = !view.delta;
  el("delta").classList.toggle("over", !!view.blocked);
  el("delta").textContent = view.delta || "";
  el("summary").classList.toggle("over", !!view.blocked);
  el("load").replaceChildren();
  if (view.load) {
    el("load").append(element("span", "Traffic"));
    for (const n of [1, 2, 3]) {
      const a = link("#example/" + view.key + "/" + n, n + "×");
      if (n === view.load) a.setAttribute("aria-current", "true");
      el("load").append(a);
    }
  }
  el("graph").replaceChildren();
  for (const [name, items] of view.columns) {
    const col = element("div", null, "col"),
      body = element("div", null, "nodes");
    body.append(...items.map(node));
    col.append(element("h3", name), body);
    el("graph").append(col);
  }
  el("network").hidden = !view.columns.length;
  if (view.pages > 1) {
    const controls = element("div", null, "apart");
    controls.append(paginate(-1), element("span", page + 1 + " / " + view.pages), paginate(1));
    el("hint").append(controls);
  }
  el("explain").replaceChildren(...view.details);
  el("explain").classList.toggle("blocked", !!view.blocked);
  el("explain").hidden = !view.details.length;

  el("promptFallback").hidden = true;
  el("prompt").value = view.prompt;
  for (const a of el("results").querySelectorAll("a")) {
    if (a.hash === location.hash) a.setAttribute("aria-current", "page");
    else a.removeAttribute("aria-current");
  }
  draw();
}

function toggleBrowse(open) {
  el("library").classList.toggle("open", open);
  el("open").setAttribute("aria-expanded", String(open));
  document.body.classList.toggle("browsing", open);
  document.querySelector("header").inert = open;
  document.querySelector(".content").inert = open;
  if (open) el("query").focus();
}
let visible = 40;
function search(more = false) {
  const type = el("type").value;
  const [label, values, title] = types[type];
  el("checks").hidden = type !== "service";
  el("query").placeholder = "Search " + label.toLowerCase() + "…";
  const q = el("query").value.trim().toLowerCase();
  const results = keys(values).filter((id) => {
    const p = values[id];
    if (
      type === "service" &&
      ((el("free").checked && !p.free) || (el("card").checked && p.card_required !== false))
    )
      return false;
    const text = [id, title(id), ...(p.categories || [])].join(" ").toLowerCase();
    return q.split(/\s+/).every((w) => text.includes(w));
  });
  if (type === "service") {
    // Start with recurring offers used by the most designs. This only orders the browser list.
    results.sort(
      (a, b) =>
        Number(services[b].free) - Number(services[a].free) ||
        byService[b].design.length - byService[a].design.length,
    );
  }
  if (q)
    results.sort(
      (a, b) => Number(b === q) - Number(a === q) || Number(b.startsWith(q)) - Number(a.startsWith(q)),
    );
  visible = more ? visible + 40 : 40;
  el("count").textContent = results.length + " of " + keys(values).length + " " + label.toLowerCase();
  const list = el("results");
  const scroll = more ? list.scrollTop : 0;
  list.replaceChildren();
  if (!results.length) list.append(element("p", "No matches. Try another search or reset the filters."));
  for (const id of results.slice(0, visible)) {
    const a = link("#" + type + "/" + id, title(id), "result");
    const p = values[id];
    a.append(element("small", type === "service" ? offer(p) + " · " + card(p) : id));
    a.onclick = () => {
      toggleBrowse(false);
      if (a.hash === location.hash) el("title").focus();
    };
    list.append(a);
  }
  if (results.length > visible) {
    const button = element("button", "Show more");
    button.onclick = () => {
      const start = visible;
      search(true);
      list.children[start].focus({ preventScroll: true });
    };
    list.append(button);
  }
  list.scrollTop = scroll;
}
for (const [key, [label, records]] of entries(types)) {
  el("type").add(new Option(label + " (" + keys(records).length + ")", key));
}
el("query").oninput = el("card").onchange = el("free").onchange = () => search();
el("type").onchange = () => {
  el("query").value = "";
  search();
};
el("reset").onclick = () => {
  el("query").value = "";
  el("free").checked = el("card").checked = false;
  search();
};
el("open").onclick = () => toggleBrowse(true);
el("close").onclick = () => {
  toggleBrowse(false);
  el("open").focus();
};
mobile.onchange = () => toggleBrowse(false);
document.onkeydown = (e) => {
  if (document.querySelector("dialog[open]")) return;
  if (e.key === "Escape" && el("library").classList.contains("open")) el("close").click();
  if (e.key === "/" && !e.ctrlKey && !e.metaKey && !e.altKey && !e.target.matches("input,select,textarea")) {
    e.preventDefault();
    if (!view) {
      el("find").focus();
      return;
    }
    if (mobile.matches) toggleBrowse(true);
    el("query").focus();
  }
};
el("foot").textContent =
  "Stackpaca " +
  version +
  " · " +
  keys(services).length +
  " services and tools · " +
  members((p) => p.free).length +
  " recurring free offers · " +
  keys(designs).length +
  " designs. No account access. Confirm current terms with each provider.";
el("homeLink").onclick = (e) => {
  if (!view) {
    e.preventDefault();
    el("collection").scrollIntoView({
      behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth",
    });
    el("libraryTitle").focus({ preventScroll: true });
  }
};
document.querySelector(".brand").onclick = (e) => {
  if (!view) {
    e.preventDefault();
    window.scrollTo(0, 0);
  }
};
history.scrollRestoration = "manual";
window.addEventListener("hashchange", () => {
  document.querySelector("dialog[open]")?.close();
  if (el("library").classList.contains("open")) toggleBrowse(false);
  page = 0;
  const before = view;
  if (!before) homeScroll = scrollY;
  render();
  if (!view) {
    window.scrollTo(0, homeScroll);
    if (before?.owner && !before.mixed)
      el("cards")
        .querySelector('[href="#example/' + before.owner + '"]')
        ?.focus({ preventScroll: true });
    return;
  }
  if (view.owner && before?.owner === view.owner) {
    const section = before.key === view.key ? "load" : "examples";
    el(section).querySelector("[aria-current]")?.focus({ preventScroll: true });
    return;
  }
  window.scrollTo(0, 0);
  el("title").focus({ preventScroll: true });
});
search();
render();
new ResizeObserver(draw).observe(el("network"));
