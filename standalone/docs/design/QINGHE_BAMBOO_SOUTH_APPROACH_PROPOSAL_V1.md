# Bamboo south approach proposal V1

**Disposition: rejected by ordinary Main-host collision test.** The candidate takes the existing west-loop route south of the district, contacts the south edge near the brown trail's visible endpoint, then curves along that trail to V49's center approach. It avoids the straight root/log crossings, but the attempted northwestern bend runs into the `southern_understory` footprint. The player stopped at `(870.0038, 687.0667)` before target `(858,676)`.

![South approach proposal](QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V1.png)

Pink marks the attempted 24 px actor corridor over the current road and district audit. The failed 12.6-second route recording and collision frame are retained in [V1 evidence](../../labs/standalone_qinghe/evidence/bamboo_south_approach_v1/EVIDENCE.md). The frame points to a concrete clearance issue; test an east-side bypass before changing any prop or collision.

Source image hashes, world-space waypoints, and the validation gate are in [`QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V1.json`](QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V1.json). The generator is [`tools/build_bamboo_south_approach_proposal.py`](../../tools/build_bamboo_south_approach_proposal.py).
