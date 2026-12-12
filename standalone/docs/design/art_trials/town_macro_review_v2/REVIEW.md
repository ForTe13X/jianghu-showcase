# Qinghe Town live macro and floor review V2

**Date:** 2026-10-02. **Scope:** isolated standalone project, normal Main new-game flow. The source checkout is not used for this trial.

## Decision from the whole-town view

The [live whole-town capture](whole_town_main_final.png) shows one continuous west-east spine, a central market square, three readable northern service frontages, and three southern service frontages. The six entrances and their connecting lanes are placed coherently at this scale. Keep the current road and building coordinates while reviewing floor circulation, furnishings, and the remaining service actions. The empty grass near some outer edges can be addressed as block-edge composition after the active routes are settled; it does not justify moving the six doors now.

This adjudicates the earlier [macro block proposal](../../QINGHE_TOWN_MACRO_BLOCK_PROPOSAL_V1.md) against a Main-host rendered view. The proposal image remains planning material, not runtime art. The whole-town driver is [capture_town_whole_v2.gd](capture_town_whole_v2.gd); its Movie Maker log is [whole_town_main_v2.log](whole_town_main_v2.log). Its shot hides the HUD and zooms out for a diagnostic view. It is not a normal player camera.

## Six ground-floor survey

The [29.88-second H.264 gameplay recording](town_floor_survey_v2_walkin.mp4) starts at the real west-gate New Game spawn, moves through the Town with ordinary directional input, enters each of the six buildings with E, walks into the furnished first floor, returns to the door, and exits with E. The driver uses a short collision-aware cell route inside each room so a furnishing cannot falsely turn the survey into a stalled straight-line walk. The [Movie Maker log](town_floor_survey_v2_walkin.log) reports 1,793 frames at 1280×720/60 fps, 4,203px of exterior movement, all six floor-1 entries and exits, and unchanged canonical state hash and world RNG cursors. The successful dry run is also recorded in [town_floor_survey_v2_dryrun.log](town_floor_survey_v2_dryrun.log).

| Floor 1 | Furnishing instances in live depth projection | Runtime still |
| --- | ---: | --- |
| Yunshang Cloth | 16 | [PNG](yunshang_cloth_floor1.png) |
| Huichun Clinic | 16 | [PNG](huichun_clinic_floor1.png) |
| East Teahouse | 17 | [PNG](east_teahouse_floor1.png) |
| Post Station | 14 | [PNG](post_station_floor1.png) |
| Sihai Inn | 15 | [PNG](sihai_inn_floor1.png) |
| Six Doors | 15 | [PNG](six_doors_floor1.png) |

All six stills were inspected. The north-facing rooms show their main furnishing groups and resident positions clearly once the player steps away from the exit. The southern rooms use the ordinary follow camera, so their lower extent is cropped in some frames; the recording proves the visited route, not a complete wall-to-wall presentation of every room. The extracted [MP4 check frame](town_floor_survey_v2_mp4_check.png) confirms the encoded video shows live street movement.

## Eight-floor follow-through

The [V3 Main-host recording](town_floor_survey_v3_eight_floors.mp4) extends the same six-door route through both authored staircases. The player ascends and descends the Yunshang Cloth and Sihai Inn stairs with E, walks across each furnished upper floor, then returns to the exterior route. The [V3 log](town_floor_survey_v3_eight_floors.log) reports 2,481 frames / 41.35 seconds at 1280×720/60 fps, all eight floors, 4,203px of exterior travel, and unchanged canonical state/world RNG. Godot MCP Pro compiled [the V3 driver](capture_town_floors_v3.gd) before capture.

The reviewed [Cloth upper-floor still](v3_yunshang_cloth_floor2.png) shows 11 furnishing instances, the family sleeping arrangement, and a clear stair return. The reviewed [Inn upper-floor still](v3_sihai_inn_floor2.png) shows 10 furnishing instances, four guest-bed bays, and a clear route from the stair to the center. The first Inn shot focused the rest offer and obscured the floor; the accepted shot moves to an unobstructed center point. The decoded [MP4 check frame](town_floor_survey_v3_mp4_check.png) confirms the transcoded street footage. V3 also saved its six `v3_*_floor1.png` ground-floor stills.

## Continuous civic prop interactions

The [V4 Main-host gameplay recording](town_civic_v4.mp4) retains the eight-floor route and adds ordinary-input approaches to two functional, separately instanced furniture props. In the Post Station, the player reaches the ledger on `(44,45)`, sees its focus, opens the live west-gate journey quote with E, closes it with E, and walks back out. In Six Doors, the player reaches the docket on `(80,42)`, opens the current law/heat record with E, closes it with E, and walks back out. Reviewed captures: [Post focus](v4_post_station_focus.png), [Post detail](v4_post_station_detail.png), [Six Doors focus](v4_six_doors_focus.png), and [Six Doors detail](v4_six_doors_detail.png).

The [V4 log](town_civic_v4.log) reports 2,714 frames / 45.23 seconds at 1280×720/60 fps, all eight floors, both civic detail interactions, all six exits, 4,203px of exterior movement, and unchanged canonical state/world RNG. [The V4 driver](capture_town_civic_v4.gd) was compiled with Godot MCP Pro and also passed a separate [dry run](town_civic_v4_dryrun.log). These are read-only interactions; this recording does not prove item purchase, tea consumption, rest payment, armor equip, or a changed-law docket scenario.

## Cloth rack equip route

The [V5 gameplay recording](town_cloth_v5.mp4) starts at the real west-gate New Game spawn, walks to the Cloth Shop door and then to the rack through ordinary input, opens the wardrobe journal with E, selects its visible equip button, closes the journal, and exits through the door. One `item.armor.qingzhu_jia` is **staged as owned in an isolated evidence save before movement**; this run does not prove normal acquisition. The equip decision itself follows the normal journal button into Main's canonical state/save path.

The [V5 log](town_cloth_v5.log) reports 308 frames / 5.13 seconds at 1280×720/60 fps, `inventory.equipped.armor == item.armor.qingzhu_jia`, a valid game state, saved state equal to the live state, and unchanged world RNG. The [rack focus](town_cloth_v5_rack_focus.png), [journal offer](town_cloth_v5_journal.png), [equipped result](town_cloth_v5_equipped.png), and [exit](town_cloth_v5_exited.png) were inspected. A [decoded MP4 frame](town_cloth_v5_mp4_check.png) confirms playable room footage. Godot MCP Pro compiled [the V5 driver](capture_town_cloth_v5.gd), and its separate [dry run](town_cloth_v5_dryrun.log) passed.

## Clinic herb recovery route

The [V6 gameplay recording](town_clinic_v6.mp4) walks from the west gate to the Clinic, enters, reaches the herb display through its furniture collision, opens recovery with E, uses the visible medicine option, and walks back out. **HP 40 and one `item.consumable.jinchuang_yao` are staged in an isolated evidence save before movement**; this run does not prove normal medicine acquisition. Main commits the recovery and save. The [V6 log](town_clinic_v6.log) reports 449 frames / 7.48 seconds at 1280×720/60 fps, HP 40→50, medicine ownership 1→0, a valid state, live/save equality, and unchanged world RNG.

The reviewed [herb focus](town_clinic_v6_herbs_focus.png), [recovery offer](town_clinic_v6_recovery_offer.png), [medicine result](town_clinic_v6_medicine_result.png), and [exit](town_clinic_v6_exited.png) show the action in its room. A [decoded MP4 frame](town_clinic_v6_mp4_check.png) confirms the H.264 room footage. Godot MCP Pro compiled [the V6 driver](capture_town_clinic_v6.gd) after the editor was restarted; the separate [dry run](town_clinic_v6_dryrun.log) also passed.

## Teahouse urn transaction route

The [V7 gameplay recording](town_tea_v7.mp4) starts at the west-gate New Game spawn, walks to the Teahouse, enters with E, navigates around furnishing collision to the urn, exchanges grain for tea with E, and exits by ordinary input. **Satiety 73 and two grain are staged in an isolated evidence save before movement**; normal grain acquisition is not established by this run. Main commits grain 2→1 and satiety 73→93, saves the matching valid state, and makes the daily tea action unavailable. The [V7 log](town_tea_v7.log) reports 517 frames / 8.62 seconds at 1280×720/60 fps and unchanged world RNG. The [urn focus](town_tea_v7_urn_focus.png), [tea result](town_tea_v7_tea_result.png), and [exit](town_tea_v7_exited.png) were inspected; [a decoded MP4 frame](town_tea_v7_mp4_check.png) checks the H.264 export. Godot MCP Pro compiled [the V7 driver](capture_town_tea_v7.gd), and its separate [dry run](town_tea_v7_dryrun.log) passed.

## Inn bed and paid rest route

The [V8 gameplay recording](town_inn_v8.mp4) starts at the west gate, enters Sihai Inn with E, ascends its stair, reaches the guest-room rest zone through furnishing collision, opens the bed offer with E, confirms the visible paid rest action, descends the stair, and exits by ordinary input. **HP 40 and coin 100 are staged in an isolated evidence save before movement**; this does not prove normal injury or coin acquisition. Main commits coin 100→95 and HP 40→70, with valid live/save equality and unchanged world RNG. The [V8 log](town_inn_v8.log) reports 664 frames / 11.07 seconds at 1280×720/60 fps. Godot MCP Pro compiled [the V8 driver](capture_town_inn_v8.gd); the accepted [fixed-fps dry run](town_inn_v8_post_ui_dryrun.log) passed. An earlier non-fixed dry run intermittently missed stair E before the next non-fixed run passed; the accepted fixed-fps Movie Maker run completed both stairs.

Native inspection of the first bed focus found the context card obscured the bed and player ([before](town_inn_v8_bed_focus_before.png)). The Town interaction-sheet layout now places the housing-rest card at the right of the guest room. The revised [bed focus](town_inn_v8_bed_focus.png), [confirmation](town_inn_v8_confirmation.png), [rest result](town_inn_v8_rest_result.png), and [exit](town_inn_v8_exited.png) were inspected; [a decoded MP4 frame](town_inn_v8_mp4_check.png) confirms the modal in the H.264 export. Focused Town UI GUT passed 18/18 tests with 195 assertions, and Living Town GUT passed 37/37 tests with 1,409 assertions ([UI log](town_inn_v8_ui_gut.log), [Living log](town_inn_v8_living_gut.log)). The complete regression was not rerun for this localized layout change.

## Cookbook application and next gate

The local [PixelLab cookbook](../../../../../pixellab/COOKBOOK.md) is a synthesis of recorded tutorials, not a current PixelLab API specification. Recipe 3 supports this order for interiors: floor footprint and player scale, then walls/door clearance, furnishing size and view, reusable accepted props, and finally runtime navigation. Recipe 2 is the production route for a coordinated movable prop family and object states; Recipe 11 adds source, native size, export, collision, occlusion, anchor, and actual interaction checks. No new PixelLab asset was generated in this review.

All six serviced sites now have an ordinary entrance-to-action-to-exit route: read-only Post ledger and Six Doors docket, and staged-resource Cloth, Clinic, Teahouse and Inn transactions. The changed-law docket scenario and normal acquisition of armor, medicine, grain and rest payment remain open. Return to region-scale composition and route contacts before additional Town prop polish. If Town composition changes are proposed, first capture the southern interiors with room-wide diagnostic views, then commission only PixelLab furnishings that fill a demonstrated gap. Keep accepted reference style, actor scale, separate prop scenes and Main-owned actions.

## Integrity

- `whole_town_main_final.png` SHA-256: `08636A671F3D33D9C0133CE0B1B8EF1C798CD42924CA59C1257AA27B1B9BEA54`
- `town_floor_survey_v2_walkin.mp4` SHA-256: `48042C9F19C336BFD79E502714E07813CC575BA943BF62A00848E18E1FF03EAC`
- `town_floor_survey_v3_eight_floors.mp4` SHA-256: `52C7A09A0BD49E47AC191DFF0C035D3EB2E0E910F4C91E972AA38F2BD19C64EE`
- `town_civic_v4.mp4` SHA-256: `D20EF7953F998A60911FA60770EB432F447E2E437E7B46098D047741E2010FC8`
- `town_cloth_v5.mp4` SHA-256: `C180CD54B6669B83BE5E55451E98F98AAFB93772699567EE15A6A4D7A0682B0F`
- `town_clinic_v6.mp4` SHA-256: `AB79C5E6B4BB9F95C135CCE743B5DFADEC35DB2779FD125D0A67997A556E32DC`
- `town_tea_v7.mp4` SHA-256: `D0BECF90075526478EF75D2117B08F610264B639522ED91F8406B98F7714B3AC`
- `town_inn_v8.mp4` SHA-256: `96C2BB2F8E573651C1A8A2EA8F122F7543A1561CDAB86C7AD0C0115C395FAB84`
- Godot MCP Pro reloaded and compiled the floor, civic, Cloth, Clinic, Teahouse and Inn drivers. The recordings and stills cover the specified routes and actions with their disclosed fixtures; they do not establish normal resource acquisition, changed-law docket behavior, Continue, export or whole-game completion.
