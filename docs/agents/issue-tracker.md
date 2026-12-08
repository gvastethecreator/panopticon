# Project tracker: GitHub plus local mirrors

GitHub Issues and Project 9 hold live work state. Local Markdown holds briefs, decisions, evidence, and handoffs.

## Identity

- Repository: `gvastethecreator/panopticon`
- Project owner: `gvastethecreator`
- Project number: `9`
- Project title: `Panopticon`
- Project URL: `https://github.com/users/gvastethecreator/projects/9`
- Local root: `.scratch/panopticon/`
- `gh` on this machine: 2.106.1. By-name Project fields and issue parent/blocking flags are available.

## Authority

- GitHub owns open or closed state, assignees, comments, native dependencies, labels, and Project field values.
- Local files own expanded task context, decisions, verification evidence, and offline handoff notes.
- Shared fields must match: title, category, triage state, execution state, source, dependencies, acceptance criteria, and outcome.
- Do not copy the full GitHub comment history into local files. Add durable decisions and proof to `## Sync log`.

## Local layout

- Spec: `.scratch/panopticon/spec.md` (`PRD.md` remains compatible).
- Ticket mirrors: `.scratch/panopticon/issues/<NN>-<slug>.md`. Never under `docs/`.
- Rejected requests: `.scratch/panopticon/out-of-scope/<concept>.md`.
- Execution state: `.scratch/planning/`.
- Wayfinding mirrors: `.scratch/wayfinder/<effort-slug>/`.
- Hygiene archive: `.scratch/archive/<YYYY-MM-DD>-<slug>/`. Unique leftover docs, not tickets.

Each mirrored ticket starts with these fields:

```markdown
# <NN>: <title>

GitHub issue: <url-or-pending>
GitHub project: https://github.com/users/gvastethecreator/projects/9
Sync: pending | synced | conflict
Last synced: <ISO-8601-or-never>
Remote updated: <ISO-8601-or-unknown>
Category: bug | enhancement
Status: needs-triage | needs-info | ready-for-agent | ready-for-human | wontfix
Project status: Todo | In Progress | Done
Execution: queued | active | blocked | finished
Type: AFK | HITL
Source: <spec path, issue URL, or conversation>
Blocked by: <GitHub issue numbers or None>
```

## Sync protocol

1. Read the Issue, Project item, and local mirror before a mutation.
2. If both surfaces changed after `Last synced`, set `Sync: conflict` and stop.
3. Write the local draft with `Sync: pending` before remote creation.
4. Create or update the GitHub Issue. Use native parent and blocking relationships when available.
5. Add the Issue to Project 9 under `gvastethecreator`.
6. Set the Project `Status` field to `Todo`, `In Progress`, or `Done`.
7. Update the local identifiers, shared fields, timestamps, and `Sync: synced`.
8. If a step fails, record the failed step under `## Sync log`. Retry from the stored Issue URL.

Never create a second Issue because Project insertion, field editing, or local patching failed.

## GitHub commands

Pass `-R gvastethecreator/panopticon` on every issue command.

```powershell
gh issue view <number> -R gvastethecreator/panopticon --json number,title,state,body,labels,assignees,comments,updatedAt,url
gh project view 9 --owner gvastethecreator --format json
gh project field-list 9 --owner gvastethecreator --format json
gh project item-list 9 --owner gvastethecreator --limit 200 --format json --field Status
gh project item-add 9 --owner gvastethecreator --url <issue-url>
gh project item-edit 9 --owner gvastethecreator --url <issue-url> --field Status --value <Todo|In Progress|Done>
gh issue create -R gvastethecreator/panopticon --title <title> --body-file <path> --parent <parent-number> --blocked-by <number,number>
gh issue edit <issue-number> -R gvastethecreator/panopticon --parent <parent-number> --add-blocked-by <number>
gh api repos/gvastethecreator/panopticon/issues/<number> --jq .issue_dependencies_summary.blocked_by
gh issue comment <number> -R gvastethecreator/panopticon --body-file <path>
gh issue close <number> -R gvastethecreator/panopticon
```

Omit `--parent` or `--blocked-by` when that relationship does not apply.

- Open blockers: `issue_dependencies_summary.blocked_by` counts open blockers only; 0 means startable. `total_blocked_by` and `gh issue view --json blockedBy` include closed blockers.
- Closing: post the proof or reason with `gh issue comment`, then close. On an issue that is already closed, `gh issue close --comment` prints a warning, drops the comment, and exits 0.

## Triage and implementation

- Triage changes update one category label, one triage label, and their local fields.
- Starting implementation assigns the Issue, sets Project status to `In Progress` and local `Execution:` to `active`, and updates the local mirror.
- Verified completion posts proof, closes the Issue, sets Project status to `Done` and local `Execution:` to `finished`, and updates the local mirror.
- A blocker keeps the Issue open. Project `Status` has no blocked option. Record the blocker on GitHub, leave Status at `In Progress`, and set local `Execution: blocked`.

## Wayfinding operations

- Create the map as a GitHub Issue with `wayfinder:map`. Mirror it at `.scratch/wayfinder/<effort-slug>/map.md`.
- Create decision tickets as native sub-issues. Mirror them under `.scratch/wayfinder/<effort-slug>/tickets/`.
- Use native blocked-by relationships. Mirror the same Issue numbers in `Blocked by:`.
- Claim a ticket with an assignee, `In Progress`, and local `Execution: active`.
- Resolve a ticket with a GitHub comment and close, `Done`, and a local `## Answer` plus sync log.
