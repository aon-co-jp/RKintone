# RKintone — Codex / ChatGPT

## Working in RKintone

Read [POLICY.md](POLICY.md) and the relevant section of [PORTING.md](PORTING.md). Treat historical handoff messages as context.

For a RACCESS round trip, compare the field order, codes, labels and required flags before and after conversion.

Use the 48 checks at `a068cdf` as a historical baseline. Record the revision for each new run.

RACCESS との往復変換では、項目順、コード、ラベル、必須指定を変換前後で比較します。

過去の基準は `a068cdf` の48件です。再検証ごとに対象コミットを記録します。

Keep API changes backward compatible and versionless. Do not introduce REST. Report checks run and checks skipped. Update README.md and README.japan.md together with identical commands and paths.
