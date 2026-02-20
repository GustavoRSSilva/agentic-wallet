# Open Agent Wallet - V1 PRD + API Contract

## 1. Product Requirements Document (PRD)

## 1.1 Product Name
Open Agent Wallet

## 1.2 Summary
Open Agent Wallet is a shared, policy-controlled wallet platform that allows multiple human users and software agents to operate on the same wallet safely. All agent actions are constrained by explicit policy, approval workflows, and auditable execution.

## 1.3 Problem
Current wallets are either:
- single-user and hard to operate in teams, or
- multi-user but not designed for autonomous agents.

Teams need a wallet that enables agent automation without giving unrestricted signing power.

## 1.4 Goals (V1)
- Support shared wallets with multi-user role-based access control.
- Enable agent-initiated transactions under strict policy constraints.
- Provide risk-based approval workflows (auto, 1-approver, 2-approver).
- Guarantee complete auditability of requests, approvals, and execution.
- Provide emergency controls (pause and revoke).

## 1.5 Non-Goals (V1)
- Cross-chain smart routing/bridging.
- Advanced DeFi strategy automation.
- FIAT on/off-ramp integration.
- Mobile app.

## 1.6 Users
- Wallet Owner: creates wallet, full control.
- Admin: manages members, policies, and agent access.
- Approver: approves medium/high risk actions.
- Operator: can initiate allowed actions but not manage policy.
- Viewer: read-only.
- Agent Principal: non-human identity authenticated by scoped credentials.

## 1.7 Core Use Cases
1. Admin creates a shared wallet and invites users.
2. Admin issues a scoped credential to an agent with transaction constraints.
3. Agent requests a transfer.
4. Policy engine evaluates risk and required approvals.
5. Transaction is auto-executed or queued for approval.
6. Approvers sign off; execution service submits transaction.
7. Audit log stores full decision and execution trail.

## 1.8 Functional Requirements
1. Wallet & Membership
- Create wallet.
- Invite users and assign roles.
- List members and role assignments.

2. Agent Identity
- Create agent principal per wallet.
- Issue scoped API credential with expiry.
- Revoke agent credential.

3. Policy Management
- Define wallet-level policy rules:
  - per-tx spend limit,
  - daily spend cap,
  - destination allowlist,
  - asset allowlist,
  - chain allowlist,
  - time window constraints,
  - approval thresholds by risk level.
- Version policy with change history.

4. Transaction Request and Decisioning
- Agent/user submits transaction intent.
- System simulates transaction and computes risk score/reasons.
- System decides:
  - `APPROVED_AUTO`
  - `PENDING_APPROVAL`
  - `REJECTED_POLICY`

5. Approvals
- Request approval for pending transactions.
- Track required/received approvals.
- Enforce unique approvers and role constraints.

6. Execution
- Execute approved transaction.
- Record on-chain tx hash and status.

7. Audit and Monitoring
- Append-only event log for each action.
- Query logs by wallet, actor, transaction, time range.

8. Safety Controls
- Pause/unpause wallet execution.
- Emergency revoke all active agent credentials.

## 1.9 Non-Functional Requirements
- Security: least privilege, short-lived credentials, encryption at rest/in transit.
- Availability: 99.9% monthly API uptime target.
- Latency:
  - policy evaluation < 500 ms p95,
  - tx request response < 2 s p95 (excluding chain finality).
- Audit durability: no event loss; immutable write-once semantics.
- Compliance readiness: structured logs exportable for SOC2 evidence workflows.

## 1.10 Success Metrics (V1)
- 95% of policy-compliant low-risk txs auto-approved.
- 0 high-severity incidents from policy bypass.
- < 5 minutes median approval cycle for medium-risk txs.
- 100% of executed txs have complete audit trail.

## 1.11 Risks and Mitigations
- Misconfigured policy -> provide safe defaults and policy simulator.
- Agent credential leakage -> short TTL, scoped permissions, rapid revoke endpoint.
- Approval fatigue -> risk bucketing and threshold rules.
- Chain failures/reorgs -> execution retries and status reconciliation workers.

## 2. V1 API Contract

Base URL: `/v1`

Content-Type: `application/json`

Time format: RFC3339 UTC (example: `2026-02-19T18:20:00Z`)

Idempotency: mutation endpoints support `Idempotency-Key` header.

## 2.1 Authentication & Authorization

Auth methods:
- Human users: OAuth2/JWT bearer token.
- Agents: wallet-scoped API key pair:
  - `X-Agent-Key-Id`
  - `X-Agent-Signature` (HMAC over method + path + body + timestamp)
  - `X-Agent-Timestamp`

Authorization:
- RBAC + policy checks.
- Every endpoint enforces role permission matrix.

## 2.2 Common Resource Models

```json
{
  "Wallet": {
    "id": "wal_123",
    "name": "Treasury Wallet",
    "status": "ACTIVE",
    "createdAt": "2026-02-19T18:20:00Z"
  },
  "Member": {
    "userId": "usr_123",
    "role": "ADMIN",
    "status": "ACTIVE"
  },
  "AgentPrincipal": {
    "id": "agt_123",
    "walletId": "wal_123",
    "name": "rebalance-bot",
    "status": "ACTIVE"
  },
  "Policy": {
    "id": "pol_123",
    "walletId": "wal_123",
    "version": 3,
    "rules": {},
    "createdAt": "2026-02-19T18:20:00Z"
  },
  "TxRequest": {
    "id": "txr_123",
    "walletId": "wal_123",
    "requestedByType": "AGENT",
    "requestedById": "agt_123",
    "chainId": "eip155:1",
    "asset": "USDC",
    "amount": "250.00",
    "to": "0xabc...",
    "status": "PENDING_APPROVAL",
    "riskLevel": "MEDIUM",
    "policyDecision": {
      "result": "PENDING_APPROVAL",
      "reasons": ["Amount exceeds auto-approval threshold"]
    },
    "createdAt": "2026-02-19T18:20:00Z"
  },
  "Approval": {
    "id": "apr_123",
    "txRequestId": "txr_123",
    "approverUserId": "usr_456",
    "decision": "APPROVE",
    "createdAt": "2026-02-19T18:21:00Z"
  },
  "Execution": {
    "id": "exe_123",
    "txRequestId": "txr_123",
    "chainTxHash": "0xdef...",
    "status": "SUBMITTED",
    "submittedAt": "2026-02-19T18:22:00Z"
  }
}
```

## 2.3 Policy Schema (V1)

```json
{
  "dailySpendCapUsd": "10000.00",
  "perTxLimitUsd": "1000.00",
  "allowedChains": ["eip155:1", "eip155:8453"],
  "allowedAssets": ["USDC", "ETH"],
  "destinationAllowlist": ["0xabc...", "0xdef..."],
  "timeWindowsUtc": [
    {"start": "08:00", "end": "20:00"}
  ],
  "riskTiers": {
    "LOW": {
      "maxAmountUsd": "250.00",
      "requiredApprovals": 0
    },
    "MEDIUM": {
      "maxAmountUsd": "1000.00",
      "requiredApprovals": 1
    },
    "HIGH": {
      "maxAmountUsd": "10000.00",
      "requiredApprovals": 2
    }
  },
  "cooldownSecondsAfterHighRisk": 300
}
```

## 2.4 Endpoints

## Wallets

### POST `/wallets`
Create a wallet.

Request:
```json
{
  "name": "Treasury Wallet"
}
```

Response `201`:
```json
{
  "id": "wal_123",
  "name": "Treasury Wallet",
  "status": "ACTIVE",
  "createdAt": "2026-02-19T18:20:00Z"
}
```

### GET `/wallets/{walletId}`
Get wallet metadata.

### POST `/wallets/{walletId}/pause`
Pause wallet execution (admin/owner).

### POST `/wallets/{walletId}/unpause`
Unpause wallet execution (admin/owner).

## Members

### POST `/wallets/{walletId}/members`
Add member or update role.

Request:
```json
{
  "userId": "usr_456",
  "role": "APPROVER"
}
```

### GET `/wallets/{walletId}/members`
List members.

### DELETE `/wallets/{walletId}/members/{userId}`
Remove member.

## Agent Principals

### POST `/wallets/{walletId}/agents`
Create agent principal.

Request:
```json
{
  "name": "payment-bot",
  "description": "Handles recurring vendor payouts"
}
```

### POST `/wallets/{walletId}/agents/{agentId}/credentials`
Issue scoped credential.

Request:
```json
{
  "expiresAt": "2026-02-20T18:20:00Z",
  "scopes": ["tx.request:create", "tx.request:read"]
}
```

Response `201`:
```json
{
  "keyId": "key_123",
  "secret": "redacted-once",
  "expiresAt": "2026-02-20T18:20:00Z"
}
```

### POST `/wallets/{walletId}/agents/{agentId}/revoke`
Revoke all active credentials for the agent.

## Policies

### PUT `/wallets/{walletId}/policy`
Create/update active wallet policy (versioned).

Request: policy schema in section 2.3.

Response `200`:
```json
{
  "id": "pol_123",
  "walletId": "wal_123",
  "version": 3,
  "createdAt": "2026-02-19T18:20:00Z"
}
```

### GET `/wallets/{walletId}/policy`
Get active policy.

### POST `/wallets/{walletId}/policy/simulate`
Simulate a proposed transaction against current policy.

Request:
```json
{
  "chainId": "eip155:1",
  "asset": "USDC",
  "amount": "900.00",
  "to": "0xabc..."
}
```

Response:
```json
{
  "result": "PENDING_APPROVAL",
  "riskLevel": "MEDIUM",
  "requiredApprovals": 1,
  "reasons": ["Amount exceeds LOW threshold"]
}
```

## Transaction Requests

### POST `/wallets/{walletId}/tx-requests`
Create transaction request.

Request:
```json
{
  "chainId": "eip155:1",
  "asset": "USDC",
  "amount": "250.00",
  "to": "0xabc...",
  "memo": "Vendor payment #A-1029"
}
```

Response `201`:
```json
{
  "id": "txr_123",
  "status": "APPROVED_AUTO",
  "riskLevel": "LOW",
  "requiredApprovals": 0,
  "policyDecision": {
    "result": "APPROVED_AUTO",
    "reasons": ["Within LOW risk threshold"]
  }
}
```

### GET `/wallets/{walletId}/tx-requests/{txRequestId}`
Get transaction request details.

### GET `/wallets/{walletId}/tx-requests?status=PENDING_APPROVAL`
List transaction requests (filterable by status, requester, date range).

### POST `/wallets/{walletId}/tx-requests/{txRequestId}/cancel`
Cancel pending request by initiator/admin.

## Approvals

### POST `/wallets/{walletId}/tx-requests/{txRequestId}/approvals`
Submit approval decision.

Request:
```json
{
  "decision": "APPROVE",
  "comment": "Matches vendor invoice"
}
```

Response:
```json
{
  "txRequestId": "txr_123",
  "requiredApprovals": 2,
  "receivedApprovals": 1,
  "status": "PENDING_APPROVAL"
}
```

## Execution

### POST `/wallets/{walletId}/tx-requests/{txRequestId}/execute`
Execute approved request (can also auto-run by worker).

Response:
```json
{
  "executionId": "exe_123",
  "status": "SUBMITTED",
  "chainTxHash": "0xdef..."
}
```

### GET `/wallets/{walletId}/executions/{executionId}`
Get execution status (`SUBMITTED`, `CONFIRMED`, `FAILED`).

## Audit

### GET `/wallets/{walletId}/events`
List append-only events.

Filters:
- `entityType` (`TX_REQUEST`, `POLICY`, `MEMBER`, `AGENT`)
- `entityId`
- `actorType` (`USER`, `AGENT`, `SYSTEM`)
- `startAt`, `endAt`

## Emergency Controls

### POST `/wallets/{walletId}/emergency/revoke-agents`
Revoke all active agent credentials for wallet.

### POST `/wallets/{walletId}/emergency/freeze-execution`
Equivalent to hard pause; blocks new execution until unfreeze.

## 2.5 State Machines

## TxRequest Status
- `CREATED`
- `REJECTED_POLICY`
- `PENDING_APPROVAL`
- `APPROVED_AUTO`
- `APPROVED_MANUAL`
- `EXECUTING`
- `EXECUTED`
- `FAILED`
- `CANCELLED`

Allowed transitions:
1. `CREATED -> REJECTED_POLICY | PENDING_APPROVAL | APPROVED_AUTO`
2. `PENDING_APPROVAL -> APPROVED_MANUAL | CANCELLED | FAILED`
3. `APPROVED_AUTO | APPROVED_MANUAL -> EXECUTING`
4. `EXECUTING -> EXECUTED | FAILED`

## 2.6 Error Model

Error response:
```json
{
  "error": {
    "code": "POLICY_VIOLATION",
    "message": "Destination is not allowlisted",
    "requestId": "req_123"
  }
}
```

Standard codes:
- `UNAUTHORIZED`
- `FORBIDDEN`
- `VALIDATION_ERROR`
- `NOT_FOUND`
- `CONFLICT`
- `POLICY_VIOLATION`
- `APPROVAL_REQUIRED`
- `RATE_LIMITED`
- `INTERNAL_ERROR`

## 2.7 Rate Limits (Initial)
- Human tokens: 120 requests/minute.
- Agent credentials: 60 requests/minute per agent.
- Approval endpoints: 30 requests/minute per user.

## 2.8 Webhooks (Optional V1.1, design now)
Event callbacks:
- `tx_request.pending_approval`
- `tx_request.approved`
- `tx_request.executed`
- `tx_request.failed`
- `policy.updated`

Signed with HMAC using per-webhook secret.

## 2.9 Implementation Notes
- Persist all amount fields as decimal strings to avoid float errors.
- Use optimistic locking on policy version updates.
- Require strong customer authentication for approver actions.
- Attach policy snapshot to each tx request for deterministic audit replay.

## 3. Delivery Plan (Suggested)

Phase 1 (Weeks 1-2):
- Wallets, members, agent principals, auth foundations.

Phase 2 (Weeks 3-4):
- Policy schema, simulator, tx request flow, decision engine.

Phase 3 (Weeks 5-6):
- Approval and execution orchestration + audit trail.

Phase 4 (Weeks 7-8):
- Safety controls, hardening, load tests, security review.
