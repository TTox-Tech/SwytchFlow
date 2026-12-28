# Voice intake and reception

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Capability levels
First support text and permissioned imported notes. Next assess local recognition on available hardware. Evaluate remote recognition and synthesis only with a permitted processing path. Live inbound calls require a governed bidirectional media route, failover, lawful setup, price ceiling and reliable handoff. Outbound prospecting is outside this design.

## Call path
Disclose automation, offer language, explain purpose and present a person or text alternative before optional recording. Default to no stored audio. Stop speech on interruption. Separate acknowledgements from completed answers. After two unsuccessful clarifications offer a human. On failed transfer record a callback only if permission exists.

Never identify a client solely by incoming number. Ask only for necessary details. Read back names, currency, amounts and exact dates. A spoken promise remains a proposal for the owner. Any price change, financial operation or private record request moves to a separate verified channel.

## Trial design
Compare local inference, Sarvam and ElevenLabs with the same authorized bilingual clips. Stratify by script, accent, code switching, connection quality and speaker overlap. Measure exact critical fields, interruption stop, first audio, completion, failed transfers and total cost per usable brief. A free model does not eliminate telephony or hardware cost. [Cost and quota control](COSTS.md) and [08 · Calls and reception](phases/P08.md) own the deployment gate.

Research question · [R05 · Indic speech](research/R05.md)

Research question · [R06 · Conversation timing](research/R06.md)

Research question · [R31 · Local inference](research/R31.md)

## Referenced from
[Evidence and transfer limits](RESEARCH.md) · [08 · Calls and reception](phases/P08.md) · [Case to API and research index](TRACEABILITY.md) · [R05 · Indic speech](research/R05.md) · [R06 · Conversation timing](research/R06.md) · [R31 · Local inference](research/R31.md)
