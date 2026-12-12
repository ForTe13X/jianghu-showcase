# Selected original battle source archive

This is the closed A60 selected subset: 818 historical files, not a complete
restoration of any original packet. Historical manifests may name omitted
previews, APNGs, diagnostics and failed variants; those members are intentionally
absent. Selected historical bytes are preserved verbatim under Git -text.

The four original body/FX chains are A56, A57 R1, A58 and A59 R1. Seven obstacles
retain A27 PixelLab provenance and its limitations. PROJECT_INTERNAL_RUNTIME_USE_APPROVED_DISTRIBUTION_NOT_CLEARED
is a bounded internal engineering admission; no public distribution clearance or
exclusive ownership is asserted. HUMAN_ACCEPTANCE = NOT_RUN.

SELECTION_MANIFEST.json lists every selected file and this POLICY.md with exact
bytes/SHA256; it excludes itself and is separately pinned in the build checker.
Its source_path fields are repository-relative addresses of archived source
bytes. Historical records retain their original paths as immutable evidence,
not executable inputs or dependencies.

tools/build_qinghe_battle_original.py reads selected PNGs and retained obstacle
and import seeds. It never imports or executes archived author recipes. SVG and
required helper sources are preserved for editable provenance; regenerating
historical previews is outside this build. An exported game never reads this
archive. Reject missing/extra/casefold-alias/traversal/link/junction members.
