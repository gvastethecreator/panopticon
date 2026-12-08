# Triage fields

GitHub Issues: one category label and one triage label. Local mirrors record the same values.

## Categories

| Canonical category | GitHub label   | Meaning                    |
| ------------------ | -------------- | -------------------------- |
| `bug`              | `bug`          | Existing behavior is wrong |
| `enhancement`      | `enhancement`  | New behavior or improvement |

## Statuses

| Canonical status  | GitHub label      | Meaning                                   |
| ----------------- | ----------------- | ----------------------------------------- |
| `needs-triage`    | `needs-triage`    | Maintainer evaluation required            |
| `needs-info`      | `needs-info`      | Waiting for missing information           |
| `ready-for-agent` | `ready-for-agent` | Fully specified, ready for an AFK agent   |
| `ready-for-human` | `ready-for-human` | Requires human implementation or judgment |
| `wontfix`         | `wontfix`         | Deliberately not actioned                 |

These labels already exist on `gvastethecreator/panopticon`. Do not create a second label with the same meaning.

## Project status

Project 9 `Status` options, recorded 2026-12-07:

| Workflow state | Project value |
| -------------- | ------------- |
| Queued         | Todo          |
| Active         | In Progress   |
| Finished       | Done          |

There is no blocked Project value. Blocked work stays `In Progress` and uses local `Execution: blocked`.

When a skill changes a role, update the GitHub label and local `Category:` or `Status:` field together. When work starts or finishes, update the Project item and local `Project status:` field together.

Local `Execution:` is separate from triage `Status:`. Use `queued`, `active`, `blocked`, or `finished`.

## Workflow labels

Present:

- `spec`: parent specification for implementation tickets.
- `wayfinder:map`: parent decision map.

`wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling`, and `wayfinder:task` are not on the repo. Create one only when that wayfinder workflow is actually used.
