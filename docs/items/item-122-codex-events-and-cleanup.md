# Item 122: Codex sessions stream their events, and old event files are removed

Lane: behavior

Status: placeholder, title only. Split from item 116 before its RED (116's open decision (c)): codex's `--json` mapping to item 116's events, and the queue pass's cleanup of `<Q>.orq/events/` (a done item's files, and any session file older than 7 days). The full doc is drafted and passes its pre-RED gate before this item moves to Now.

Also in scope (from item 116's pre-merge check, 2026-12-13): the mask treats any ASCII white space as a separator in its `name: value` rule and its `Bearer` rule, so a secret separated from its name by a newline or a tab (`password:\nhunter2`, `Bearer\tabc123`) is masked before the summary's white space runs become one space.
