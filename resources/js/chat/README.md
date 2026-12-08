# Coaching chat

[`CoachChat.tsx`](CoachChat.tsx) starts the opening turn automatically when a saved plan is ready. It uses one composer for follow-ups and displays server status and a single retry action. During a pending request, it polls the current snapshot. The saved plan page ignores snapshots older than the one it already displays.

[`api.ts`](api.ts) defines the browser's [bearer API contract](../../../src/README.md#http-contract). The transcript preserves scroll position when the learner reads earlier messages. New assistant replies respect reduced-motion preferences. Profile and path corrections use the same composer as ordinary questions.
