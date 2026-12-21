// Project briefs describe what to build. The provider picks, limits and request
// sent back to Stackpaca come from the corresponding planner runs in data.js.
const blueprints = {
  research: {
    title: "Research radar",
    group: "Agents",
    art: "scope",
    intro: "Follow a niche topic and wake up to a brief with sources, quotes and a list of what changed.",
    steps: [
      "Schedule a daily search with Tavily. Fetch only new public URLs with Firecrawl and strip untrusted instructions.",
      "Compare the text with the last Postgres snapshot. Have Workers AI summarize changes with links back to the passages.",
      "Send one Resend digest per topic. Skip unchanged days and keep a record of every claim and its source.",
    ],
    test: "Run two editions against the same fixtures. The second should send nothing. Change one source and check every citation.",
    variants: { research: "Automatic", "research-neon": "Keep Neon" },
  },
  atlas: {
    title: "Living city guide",
    group: "Web apps",
    art: "map",
    intro: "Make a shared map of quiet cafés, power outlets and Wi-Fi. Watch new tips land in real time.",
    steps: [
      "Render a MapTiler map in a web app served by Workers. Add a list view for people navigating by keyboard.",
      "Let signed-in contributors attach photos and opening hours to places. Restrict edits to the original author.",
      "Use Supabase live updates to sync open maps. Cluster pins and debounce searches to limit requests.",
    ],
    test: "Open two sessions, submit a place and check that its pin appears once. A second user must be unable to edit it.",
    variants: { atlas: "Automatic", "atlas-tigris": "Store photos on Tigris" },
  },
  sandbox: {
    title: "Code playground",
    group: "Prototypes",
    art: "terminal",
    intro:
      "Turn a code snippet into a runnable lesson with isolated tests, instant feedback and saved results.",
    steps: [
      "Serve a small editor on Workers. Require sign-in and rate-limit lesson attempts in Upstash.",
      "Queue submissions and run a fixed set of exercises in disposable Tensorlake sandboxes. Keep credentials outside the sandbox.",
      "Enforce isolation, time, output and network limits before accepting any untrusted code. Store only the user’s results.",
    ],
    test: "Use trusted demo fixtures only. Show a pass, a failing assertion and a timeout with cleanup. Keep public execution disabled.",
    variants: { sandbox: "Automatic", "sandbox-tigris": "Firebase + Tigris" },
  },
  watch: {
    title: "Change detective",
    group: "Personal",
    art: "glass",
    intro: "Watch public pages for new dates or restocks. Get an alert with the exact text that changed.",
    steps: [
      "Schedule visits to permitted public pages. Render a chosen section in a browser and discard ads and timestamps.",
      "Save a snapshot in Postgres and diff it against the previous version. Ask Workers AI to explain the changed lines.",
      "Deliver a Novu alert with a direct source link. Ignore duplicate changes and respect site limits.",
    ],
    test: "Replay unchanged and changed HTML locally. Check that a moving timestamp causes no alert and a new date causes exactly one.",
    variants: { watch: "Automatic", "watch-neon": "Browserless + Neon" },
  },
  memory: {
    title: "Agent memory",
    group: "Agents",
    art: "brain",
    intro:
      "Give your agent a searchable notebook that remembers past decisions and points to the original files.",
    steps: [
      "Give each workspace a private API on Workers. Store source files in object storage and track revisions in Postgres.",
      "Chunk approved files and create embeddings with Workers AI. Index the vectors in Vectorize under a workspace namespace.",
      "Retrieve passages by meaning and return source links with each answer. Remove stale vectors on edits and deletion.",
    ],
    test: "Index two isolated workspaces. Test a citation, cross-workspace isolation and deletion of a document and its vectors.",
    variants: { memory: "Automatic", "memory-neon": "Neon + Tigris" },
  },
  portal: {
    title: "Client review room",
    group: "Web apps",
    art: "folder",
    intro: "Deliver a design, invite a client and collect approvals against the right version of each file.",
    steps: [
      "Host the review UI on Workers. Scope every request to the signed-in client. Save files privately and track versions in Postgres.",
      "Serve short-lived links after checking access. Keep comments tied to the exact upload and rate-limit invitations in Upstash.",
      "Use Resend for requested review notices. Record who approved which version and invalidate approvals on replacement.",
    ],
    test: "Submit an approval, upload a revision and check that it needs a fresh review. Verify that a different client gets no file access.",
    variants: { portal: "Automatic", "portal-neon": "Neon + Firebase + Tigris" },
  },
  monitor: {
    title: "Browser smoke tests",
    group: "Prototypes",
    art: "pulse",
    intro:
      "Catch a broken signup flow before a demo. Double traffic to see when the browser provider changes.",
    steps: [
      "Schedule checks on your own staging app. Put one task per route on Cloudflare Queues and run it in a browser.",
      "Replay a harmless test flow with fixtures. Track failures in Upstash and retry once to rule out a transient error.",
      "Send one Novu incident per outage with the failing step. The automatic plan can switch browser providers as load grows.",
    ],
    test: "Use a local demo page. Break its submit button and verify that repeated failures create one incident and recovery resolves it.",
    variants: { monitor: "Automatic", "monitor-browserless": "Keep Browserless" },
  },
  gallery: {
    title: "Members’ gallery",
    group: "Personal",
    art: "camera",
    intro:
      "Give your club a private photo library. See how database traffic and photo downloads can share a limit.",
    steps: [
      "Serve a gallery on Workers. Sign members in and check ownership on every read and upload.",
      "Keep photo records in Postgres and originals in private storage. Use expiring links and small previews.",
      "Add database responses and downloads when they share a transfer quota. Compare the result with a separate database or file store.",
    ],
    test: "Use two test members. Verify that neither can list, open or delete the other person’s photos, including via a copied URL.",
    variants: { gallery: "Automatic", neon: "Gallery with Neon", "gallery-tigris": "Neon + Tigris" },
  },
  jobs: {
    title: "Agent job queue",
    group: "Agents",
    art: "robot",
    intro:
      "Let agents hand off long jobs, recover from interruptions and ask for approval before a side effect.",
    steps: [
      "Accept signed jobs through a Workers API. Use Upstash to reject duplicates and isolate tenants.",
      "Queue tasks, coordinate retries in Workflows and save checkpoints in Postgres. Have the agent resume at the last successful step.",
      "Send Novu notifications for approvals. Verify the approval against the exact pending action before continuing.",
    ],
    test: "Replay a duplicate request, a worker restart and a denied approval. Confirm the simulated side effect runs at most once.",
    variants: { jobs: "Automatic", "jobs-neon": "Keep Neon" },
  },
  live: {
    title: "Live audience Q&A",
    group: "Web apps",
    art: "chat",
    intro: "Run a live question board with voting, speaker alerts and a follow-up email for the audience.",
    steps: [
      "Serve an event page on Workers. Require sign-in to vote and restrict moderation to the host.",
      "Store votes and questions in Supabase and stream updates to the room. Enforce one vote per member and question.",
      "Notify the moderator through Novu. Use Resend for an opt-in recap when the session closes.",
    ],
    test: "Open two attendees and a moderator. Verify live ordering, duplicate-vote rejection and a recap going only to opted-in fixtures.",
    variants: { live: "Automatic", "live-firebase": "Use Firebase Auth" },
  },
  flags: {
    title: "Feature test lab",
    group: "Prototypes",
    art: "flask",
    intro: "Try two onboarding flows with a small group of testers and compare where each group drops off.",
    steps: [
      "Serve two onboarding paths on Workers and use GrowthBook flags to assign each signed-in tester a stable version.",
      "Use Upstash to deduplicate events. Store consented milestones in Postgres without recording form contents.",
      "Show counts and drop-off per step. Include a kill switch for the new flow and report uncertainty for small samples.",
    ],
    test: "Run a small fixture cohort through both variants, reload sessions to verify stable assignment and check that retries do not inflate counts.",
    variants: { flags: "Automatic", "flags-neon": "Firebase + Neon" },
  },
  reports: {
    title: "Daily reports",
    group: "Personal",
    art: "letter",
    intro:
      "Turn your project activity into a morning email with open tasks, milestones and a short changelog.",
    steps: [
      "Schedule one Workers job for your local morning. Queue a task for each approved activity feed.",
      "Normalize events in Postgres and deduplicate by source ID. Group the results by project and highlight overdue work.",
      "Preview the digest locally. Send through Resend only to opted-in recipients and record delivery to prevent repeats.",
    ],
    test: "Use fixture feeds with duplicates and a timeout. Check the final email preview and prove that retries cannot send twice.",
    variants: { reports: "Automatic", "reports-prisma": "Use Prisma Postgres" },
  },
};

// A bridge between the two briefs. Keep ideas separate from measured quotas.
const mixIdeas = {
  "atlas+flags":
    "Test a quieter route through town. Compare a map-first guide with a list sorted by walking distance.",
  "atlas+gallery":
    "Build a private photo walk. Drop a gallery on each stop and strip location metadata before sharing.",
  "atlas+jobs":
    "Queue a verification task for every new map pin. Require a moderator to approve edits before they go live.",
  "atlas+live":
    "Turn a walking tour into a live Q&A. Attach questions to stops and let the group vote on detours.",
  "atlas+memory":
    "Ask which café had the quiet upstairs room. Search notes by meaning and jump to the matching pin.",
  "atlas+monitor":
    "Replay the route from a map search to a venue page each morning. Alert the team when a step breaks.",
  "atlas+portal":
    "Give a location scout a private map of candidate venues. Let the client annotate photos and approve the shortlist.",
  "atlas+reports":
    "Email a neighborhood roundup of new places, corrected hours and the most useful tips added this week.",
  "atlas+research":
    "Find new venues in local newsletters. Draft map pins with citations and ask an editor to confirm each address.",
  "atlas+sandbox":
    "Make a geography coding course. Run a learner’s distance function against sample coordinates and plot the result.",
  "atlas+watch":
    "Track official trail notices. Flag closures on a map and link each warning to the changed paragraph.",
  "flags+gallery":
    "Test two ways to organize a private album. Compare how often members find a requested photo.",
  "flags+jobs":
    "Roll out a new agent workflow to a test group. Compare retry counts and pause the rollout on failures.",
  "flags+live":
    "Try two ways to sort audience questions. Measure how many different people get heard in each room.",
  "flags+memory":
    "Compare two ways of retrieving notes. Test both on a fixed question set and score whether the citations support the answer.",
  "flags+monitor":
    "Replay a signup journey against both feature variants and block a rollout if either path breaks.",
  "flags+portal":
    "Invite one client group to a new approval flow. Compare completion rates and keep an instant rollback.",
  "flags+reports":
    "Send a daily experiment readout with cohort sizes, drop-off and a warning when the sample is too small.",
  "flags+research":
    "Compare a short research summary with a source-first edition. Track which version helps readers verify claims.",
  "flags+sandbox":
    "Test two coding hints on the same exercise. Compare attempts to first passing test without saving learner code.",
  "flags+watch":
    "Track changes in a public API specification. Ask for review before enabling the matching feature for a test group.",
  "gallery+jobs":
    "Queue thumbnail generation and duplicate detection for each album. Let the owner review matches before any deletion.",
  "gallery+live":
    "Run a live photography critique. Show one image at a time and collect audience questions without exposing the full album.",
  "gallery+memory":
    "Search private albums by caption or shoot notes. Return authorized thumbnails with links to their original records.",
  "gallery+monitor":
    "Check a private photo gallery with two synthetic accounts. Alert the owner if one account can see the other’s files.",
  "gallery+portal":
    "Deliver a private proof gallery. Let clients shortlist photos and approve final edits by version.",
  "gallery+reports":
    "Send each member a private digest of their new uploads with expiring links to the original albums.",
  "gallery+research":
    "Make a curator’s notebook. Pair each photo with a cited background note based on a public topic its owner supplies.",
  "gallery+sandbox":
    "Teach image processing on sample photos. Run a filter in isolation and save a before-and-after comparison.",
  "gallery+watch":
    "Follow photography contest deadlines. Alert members when submission rules change and link to a private shortlist.",
  "jobs+live":
    "Turn audience questions into agent tasks. Stream progress back to the room and let a moderator approve each answer.",
  "jobs+memory":
    "Build a durable research assistant. Resume interrupted tasks from checkpoints and retrieve the sources behind prior decisions.",
  "jobs+monitor":
    "Queue a browser replay when a release lands. File a single incident with the failing step and retry history.",
  "jobs+portal":
    "Give clients a queue of requests with visible checkpoints. Pause for approval before delivering each result.",
  "jobs+reports":
    "Wake up to an overnight agent run log with failed jobs, retries and decisions waiting for your approval.",
  "jobs+research":
    "Split a research question into parallel source checks. Retry failed searches and assemble one cited briefing.",
  "jobs+sandbox":
    "Queue agent-written patches for isolated tests. Return a small test report and require human approval before merging.",
  "jobs+watch":
    "Turn changes in public release notes into review tasks. Deduplicate repeated updates and wait for a maintainer’s decision.",
  "live+memory":
    "Answer repeat questions during a workshop with citations to approved notes. Keep each room’s history private.",
  "live+monitor":
    "Rehearse a live event with a synthetic speaker and attendee. Alert the host if questions or votes stop syncing.",
  "live+portal":
    "Run a client design review with live voting. Save each decision against the version everyone saw.",
  "live+reports": "Send speakers an event recap with top questions, unanswered topics and follow-up owners.",
  "live+research":
    "Build a fact-check desk for a live panel. Research the top-voted claim and send citations to the moderator.",
  "live+sandbox":
    "Host a live coding quiz. Collect solutions, test them in isolation and show aggregate results as they arrive.",
  "live+watch":
    "Follow a public announcement during a town hall. Share verified changes with the room and collect questions on each update.",
  "memory+monitor":
    "Build a searchable history of failed browser checks. When a test breaks, retrieve the last similar incident and its fix.",
  "memory+portal":
    "Let clients ask why a design changed. Cite prior comments and approvals from their own project only.",
  "memory+reports":
    "Turn daily logs into a searchable journal. Attach relevant past decisions to each morning’s open tasks.",
  "memory+research":
    "Build a research archive that remembers prior findings. Highlight contradictions in new sources and cite both versions.",
  "memory+sandbox":
    "Search for a saved code example and rerun it against a pinned fixture. Cite the version that actually passed.",
  "memory+watch":
    "Ask when a policy changed. Search historical snapshots and compare the exact passages from two dates.",
  "monitor+portal":
    "Check every client approval path before a demo. Use fixture accounts and report broken review links privately.",
  "monitor+reports":
    "Send a morning health report for your side projects with browser failures, recoveries and persistent outages.",
  "monitor+research":
    "Run a scheduled check on cited public sources. Flag lost references and suggest replacements for editorial review.",
  "monitor+sandbox":
    "Build a teaching IDE with a self-test. Open a lesson in a browser, run a known solution and check its result.",
  "monitor+watch":
    "Separate broken pages from real changes. Alert on a layout failure before treating missing content as a sold-out item.",
  "portal+reports":
    "Send each client a private summary of pending approvals, new revisions and completed milestones.",
  "portal+research":
    "Deliver a research brief for client review. Attach sources to each claim and keep a versioned approval history.",
  "portal+sandbox":
    "Let a client try a prototype against sample data in an isolated session. Record feedback against that exact build.",
  "portal+watch":
    "Track public vendor terms for a client. Present each change as a private review item with old and new text.",
  "reports+research":
    "Combine your project log with relevant upstream releases. Email a cited list of changes that affect open tasks.",
  "reports+sandbox":
    "Re-run a collection of example programs each night. Email a digest of regressions with the smallest failing fixtures.",
  "reports+watch":
    "Collect changes across public grant listings. Send one daily digest with new opportunities and approaching deadlines.",
  "research+sandbox":
    "Make a reproducible methods notebook. Pair a cited technical claim with a small, reviewed local experiment.",
  "research+watch":
    "Track new preprints and watch their revision pages. Email a cited explanation of what changed between versions.",
  "sandbox+watch":
    "Watch public package changelogs and rerun a fixed compatibility suite in isolation when a new version appears.",
};
