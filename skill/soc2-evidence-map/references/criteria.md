# Criteria checklist

Not legal advice. Criteria data last verified 2026-12-03.

| Rule | Criterion | Category | Evidence that counts | Suggested owner |
|---|---|---|---|---|
| SK052-R01 | CC8.1 | Security | Branch protection declared with required approving reviews above 0 | Engineering lead |
| SK052-R02 | CC7.1 | Security | A dependency scanner step in a CI workflow | Engineering lead |
| SK052-R03 | CC6.1 | Security | A file named like access-control-policy | Security lead |
| SK052-R04 | C1.1 | Confidentiality | IaC with encrypted = true or a non-empty kms_key_id | Infrastructure lead |
| SK052-R05 | CC7.4 | Security | A file named like incident-response-plan | Security lead |
| SK052-R06 | A1.3 | Availability | A file named like restore-test-log | Infrastructure lead |

Not evidence: a CODEOWNERS file alone, a dependency update bot alone, `encrypted = false`, or a
commented line.
