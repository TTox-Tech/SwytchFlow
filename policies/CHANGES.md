# Policy pack changes

`policies.json` is what Swytchcode checks before any call leaves this computer. A call that no rule allows is refused.

Every change to it also changes `PACK.sha256` in the same commit; the build fails otherwise. A change that allows something new gets a dated line here, naming the rule and why.

| Date | Item | Change and reason |
|---|---|---|
| 2026-12-28 | first pack | Nothing is allowed yet: no app is connected in this version. |
