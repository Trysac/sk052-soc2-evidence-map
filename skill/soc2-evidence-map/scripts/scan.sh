#!/bin/sh
# soc2-evidence-map lite scan: file-only, no network, never prints file contents.
# Not legal advice. Criteria data last verified 2026-12-03.
# Prints findings as file:line: RULE message. Exit 0 no findings, 1 findings, 2 usage error.

if [ "$#" -ne 1 ] || [ ! -d "$1" ]; then
  echo "usage: scan.sh <dir>" >&2
  exit 2
fi

dir=$1
found=0

gap() {
  echo ".:0: $1 $2"
  found=1
}

hits=$(grep -rsliE --include='*.tf' --include='*.yml' --include='*.yaml' --include='*.json' 'required_approving_review_count[^0-9]*[1-9]|require_code_owner_reviews[^a-z]*true' "$dir")
if [ -z "$hits" ]; then
  gap SK052-R01 "No mandatory pull request review is declared (CC8.1)"
fi

hits=$(grep -rsliE 'dependency-review-action|npm audit|yarn audit|cargo audit|pip-audit|osv-scanner|trivy|snyk|govulncheck|bundler-audit|dependency-check' "$dir"/.git*/workflows "$dir"/.gitlab-ci.yml)
if [ -z "$hits" ]; then
  gap SK052-R02 "No dependency scanning runs in CI (CC7.1)"
fi

hits=$(find "$dir" -type f \( -iname '*access-control*' -o -iname '*access_control*' -o -iname '*access-policy*' -o -iname '*access_policy*' -o -iname '*access-management*' \))
if [ -z "$hits" ]; then
  gap SK052-R03 "No access policy is documented (CC6.1)"
fi

hits=$(grep -rsliE --include='*.tf' --include='*.yml' --include='*.yaml' 'encrypted[" ]*[=:][ ]*"?true|kms_key_id[ ]*=[ ]*"[^"]|kms_master_key_id|sse_algorithm|server_side_encryption_configuration' "$dir")
if [ -z "$hits" ]; then
  gap SK052-R04 "No encryption is declared in IaC (C1.1)"
fi

hits=$(find "$dir" -type f \( -iname '*incident-response*' -o -iname '*incident_response*' -o -iname '*incident-plan*' -o -iname '*incident_plan*' \))
if [ -z "$hits" ]; then
  gap SK052-R05 "No incident response plan is documented (CC7.4)"
fi

hits=$(find "$dir" -type f \( -iname '*restore-test*' -o -iname '*restore_test*' -o -iname '*restore-drill*' -o -iname '*backup-restore*' -o -iname '*dr-test*' \))
if [ -z "$hits" ]; then
  gap SK052-R06 "No restore test is recorded (A1.3)"
fi

echo "Not legal advice. Criteria data last verified 2026-12-03." >&2
if [ "$found" -eq 1 ]; then
  exit 1
fi
exit 0
