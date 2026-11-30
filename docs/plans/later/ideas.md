---
title: Ideas
tags: [docs, plans, later]
updated: 2026-11-25
---

# Ideas

- Unattended launcher on zima: Wine + Xvfb + noVNC service pinned to zima4, a
  `build_manifest.id` watcher, and a `runs-on: zima` release job, so PTU updates without
  playing. Blockers: login that persists through 2FA, scripted update clicks, ToS on
  unattended use, 310 GB on `local-path`. ([spec](../specs/tool-data-sync.md), "[Build trigger](../specs/tool-data-sync.md#build-trigger-launcher-post-exit-hook)")

## Related

- [now](../now/todo.md): the active sprint
- [backlog](../next/backlog.md): confirmed work ahead of these ideas
- [tool-data-sync](../specs/tool-data-sync.md#build-trigger-launcher-post-exit-hook): the post-exit hook and its PTU limit, which this idea would lift
- [data pack fan-out](../../datasets/README.md#fan-out): what runs once a release is published
