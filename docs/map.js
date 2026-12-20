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
    live: "Live updates",
    gpu: "GPU",
    ai: "AI inference",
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
      mau: "Monthly active users",
      max_cpu_ms: "Peak CPU (ms)",
    }[key] || nice(key).replace(/\b(gb|mb|cpu|vcpu|usd|api|ram)\b/g, (s) => s.toUpperCase())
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

const scenarios = {
  gallery: [
    "Members’ gallery",
    "Give members a private place to upload and view their photos. Use recurring free plans with no payment card.",
  ],
  neon: [
    "Gallery with Neon",
    "Keep Postgres on Neon. Find hosting, sign-in and private storage without adding a card.",
  ],
  reports: [
    "Daily reports",
    "Run a scheduled job, queue work, save results in Postgres and email a daily summary. No card required.",
  ],
};
const featured = {
  cloudflare: "worker_requests_day",
  supabase: "transfer_gb_month",
  neon: "cu_hours_month",
  "cloudflare-queues": "operations_day",
  resend: "emails_month",
};
function exampleView(key, load) {
  const plan = examples[key][load - 1];
  const [title, description] = scenarios[key];
  const ids = unique(Object.values(plan.pick));
  const n = unique(ids.map(account)).length;
  const blocked = plan.decision === "blocked";
  const needs = entries(plan.pick).map(([r, id]) => point("role", r, brand(id)));
  const products = ids.map((id) =>
    point(
      "service",
      id,
      entries(plan.pick)
        .filter(([, s]) => s === id)
        .map(([r]) => role(r))
        .join(" · "),
      id === "cloudflare" ? "Cloudflare Workers" : brand(id),
    ),
  );
  const quotas = ids.map((id) => {
    const key = id + "." + featured[id];
    const amount = plan.demand[key],
      limit = pools[key].limit;
    const note = number(amount) + " of " + number(limit);
    return { ...point("quota", key, note), ratio: amount / limit };
  });
  const lines = entries(plan.pick).map(([r, id]) => ["role/" + r, "service/" + id]);
  ids.forEach((id, i) => lines.push(["service/" + id, quotas[i].key]));
  const why = {
    gallery:
      "One Supabase project covers sign-in, photo records and files. Using a separate sign-in provider would add an account. Database responses and downloads both count toward the same monthly transfer limit.",
    neon: "Keeping Neon narrows the available combinations. Supabase still handles sign-in and private files. The database now has its own compute allowance.",
    reports:
      "Cloudflare runs both the job and its queue under one account. Supabase holds the results. Resend checks email volume against both daily and monthly limits.",
  };
  const issue = plan.rejected.map((text) => {
    const pool = text.split(":")[0];
    return brand(pool.split(".")[0]) + " · " + meter(pool) + " exceeds the modeled allowance.";
  });
  const details = [
    element("h2", blocked ? "Setup stops at this load" : "Check existing usage before setup"),
    element("p", why[key]),
  ];
  if (blocked)
    details.push(
      element(
        "p",
        issue.join(" ") + " Every combination is blocked. Try reducing demand or changing the requirements.",
      ),
    );
  else
    details.push(
      element(
        "p",
        "Current usage is unknown. Confirm the plan and available capacity before creating anything.",
      ),
    );
  details.push(prices(ids));
  return {
    title,
    description,
    kind: "Example plan · no card",
    load,
    key,
    blocked,
    details,
    summary:
      count(plan.compared, "combination") +
      " · " +
      count(n, "account") +
      (blocked ? " · Over limit" : " · Check usage"),
    columns: [
      ["App needs", needs],
      ["Selected services", products],
      ["Sample usage", quotas],
    ],
    lines,
    hint: "Follow a node to see its connections. Usage is simulated at " + load + "× traffic.",
    prompt:
      "Use Stackpaca to plan this project. " +
      description +
      " Compare " +
      load +
      "× the sample traffic for " +
      entries(plan.pick)
        .map(([r]) => (key === "neon" && r === "postgres" ? "postgres=neon" : r))
        .join(" ") +
      ". Explain shared limits, exclusions and anything that might cost money. Keep the comparison offline. Stop before making changes.",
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
  if (view.service && !item.selected) box.append(element("span", types[item.type][3], "label"));
  box.append(element("strong", item.title));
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
function render() {
  let [, type, id] = location.hash.match(/^#([^/]+)\/(.+)$/) || [];
  if (type === "example" || !Object.hasOwn(types, type) || !Object.hasOwn(types[type][1], id)) {
    const [, key, load] = location.hash.match(/^#example\/(gallery|neon|reports)(?:\/([123]))?$/) || [];
    view = exampleView(key || "gallery", Number(load || 1));
  } else {
    view = type === "service" ? serviceView(id, page) : relatedView(type, id, page);
  }
  document.title = view.title + " · Stackpaca resource map";
  for (const k of ["kind", "title", "description", "summary", "hint"]) el(k).textContent = view[k];
  for (const a of el("examples").children) {
    if (a.hash === "#example/" + view.key) a.setAttribute("aria-current", "page");
    else a.removeAttribute("aria-current");
  }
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
  el("copy").textContent = "Copy agent prompt";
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
  if (e.key === "Escape" && el("library").classList.contains("open")) el("close").click();
  if (e.key === "/" && !e.ctrlKey && !e.metaKey && !e.altKey && !e.target.matches("input,select,textarea")) {
    e.preventDefault();
    if (mobile.matches) toggleBrowse(true);
    el("query").focus();
  }
};
el("copy").onclick = async () => {
  try {
    await navigator.clipboard.writeText(view.prompt);
    el("copy").textContent = "Prompt copied";
    clearTimeout(copyTimer);
    copyTimer = setTimeout(() => (el("copy").textContent = "Copy agent prompt"), 2200);
  } catch {
    el("promptFallback").hidden = false;
    el("prompt").select();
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
window.addEventListener("hashchange", (event) => {
  page = 0;
  render();
  if (view.load && (event.oldURL.split("#")[1] || "example/gallery").split("/")[1] === view.key) {
    el("load").querySelector("[aria-current]").focus({ preventScroll: true });
    return;
  }
  window.scrollTo(0, 0);
  el("title").focus({ preventScroll: true });
});
search();
render();
new ResizeObserver(draw).observe(el("network"));
