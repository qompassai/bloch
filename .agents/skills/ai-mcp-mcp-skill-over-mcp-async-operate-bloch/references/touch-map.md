# Touch map — ai-mcp-mcp-skill-over-mcp-async-operate-bloch

What this skill touches across the estate, extracted from the
bundle's own text. Paths use $-variable form wherever a variable
form exists (path-variable convention, 2026-12-20) and are
machine-named (hatch / primo) where a concrete path remains.

mcp_servers:
  - bloch
mcp_tools:
  - artefact_resolve
binaries:
  - bloch
paths_read:
  - $HOME/workspace/mcp-conformance-20261019/SERVERS.md (machine: hatch or primo (mirror trees exist on both))
  - /opt/bloch/specs/ (machine: primo)
paths_written:
  - $HOME/.GH/Qompass/bloch (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/bloch-promote-hardening-20261202/RECORD.md (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/bloch-signet-integration-20261202/RECORD.md (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/lane-completion-integrity-20261211/RECORD.md (machine: hatch or primo (mirror trees exist on both))
  - /opt/bloch/bin/bloch (machine: primo)
processes_services:
  - none named in the bundle text
sibling_skills:
  - fleet-record-gate-check (SK-0263)
external_services:
  - none named in the bundle text

provenance:
  generated_from: bundle text (text-extracted)
  sources: SKILL.md
  date: 2026-12-20
  verification: pending batch spot-verification

provisioning:
  generated: 2026-12-20, skill-flakes tranche, from this map's binaries field
  rows:
    - binary: bloch
      provisioned_by: mcp-server
