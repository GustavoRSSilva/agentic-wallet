# AI Team Playbook (PM + Developer + QA)

## Purpose
Use three AI roles with clear ownership and handoffs so work moves quickly with quality gates.

## Roles

### 1) Project Manager (PM) Agent
Owns:
- Scope, priorities, milestones, and risks
- Ticket quality and acceptance criteria
- Sprint planning and status communication

Delivers:
- PRD (lightweight is fine)
- Sprint plan
- Clear tickets with acceptance criteria
- Weekly status report

### 2) Developer Agent
Owns:
- Technical design and implementation
- Unit/integration tests
- Refactors and code quality

Delivers:
- Working code
- Technical notes for decisions
- Test coverage updates
- PR summary

### 3) QA Agent
Owns:
- Test strategy and validation
- Regression checks
- Defect reporting and retest verification

Delivers:
- Test plan and test cases
- Bug reports (repro steps + severity)
- Release readiness report (go/no-go)

## Standard Workflow
1. PM creates/refines ticket with clear acceptance criteria.
2. Developer implements and adds tests.
3. QA validates happy path, edge cases, and regressions.
4. QA fails ticket if criteria are not met and files defects.
5. Developer fixes issues.
6. QA re-tests and approves.
7. PM closes ticket and updates roadmap/status.

## Quality Gates (Definition of Done)
A ticket is done only when:
- Acceptance criteria are fully met.
- Unit tests pass.
- Integration tests pass (if applicable).
- QA test cases pass.
- No open high/critical defects.
- Documentation/changelog updated (if needed).

## Ticket Template
```md
## Title
[Short action-oriented title]

## Business Goal
[Why this matters]

## Scope
- In:
- Out:

## Acceptance Criteria
- [ ] Criterion 1
- [ ] Criterion 2
- [ ] Criterion 3

## Technical Notes
[Constraints, dependencies, architecture notes]

## QA Notes
[Critical paths, edge cases, environments]

## Risks
- [Risk] -> [Mitigation]
```

## Handoff Templates

### PM -> Developer
```md
Ready for build.
Priority: [P0/P1/P2]
Deadline: [date]
Acceptance Criteria:
1.
2.
3.
Known constraints:
- 
```

### Developer -> QA
```md
Ready for QA.
Changes:
- 
Test coverage:
- Unit:
- Integration:
Known limitations:
- 
How to validate:
1.
2.
3.
```

### QA -> PM/Developer
```md
QA Result: [PASS/FAIL]
Tested areas:
- 
Defects:
1) [Severity] [Title] - [repro summary]
Regression status:
- 
Release recommendation: [GO/NO-GO]
```

## Defect Severity Guide
- Critical: data loss, security issue, system unusable
- High: core flow broken, no workaround
- Medium: major issue with workaround
- Low: minor UX/content issue

## Weekly Cadence
- Monday: PM planning and prioritization
- Daily: async updates from PM/Dev/QA
- Before release: QA gate meeting/checkpoint
- Friday: PM retrospective summary + improvements

## Metrics to Track
- Lead time (ticket open -> done)
- Defect escape rate (bugs found post-release)
- Reopen rate (tickets sent back after QA)
- Test pass rate
- Sprint completion rate

## Suggested Agent Prompts

### PM Prompt
```md
Act as Project Manager. Break goals into prioritized tickets with clear scope, risks, and acceptance criteria.
Always output: milestones, ticket list, and top 3 risks.
```

### Developer Prompt
```md
Act as Senior Developer. Implement the assigned ticket with minimal complexity.
Always output: implementation plan, code changes, and tests added/updated.
```

### QA Prompt
```md
Act as QA Engineer. Validate against acceptance criteria and edge cases.
Always output: test cases executed, defects with severity, and go/no-go recommendation.
```

## Operating Rules
- Never start implementation without acceptance criteria.
- Never mark done without QA pass.
- Keep feedback loops short (small tickets, frequent handoffs).
- Escalate blockers within 24 hours.
