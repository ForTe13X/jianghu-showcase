# A27 exact prompt ledger

Every actor call is PixelLab `animate_character`, `mode=v3`, native `48x48`, directions in the exact order `south,west,east,north`, `frame_count=4`, `ai_freedom=80`, and `keep_first_frame=false`. All are identity-preserving source-candidate calls. Every FX/obstacle call uses a fixed seed, transparent output, and no text.

Technical remediation was limited to two one-time retries. Chen Yu `fist_thunder_pulse/north` used the same prompt plus: "Keep the entire visible silhouette safely inside the original 48x48 canvas in all four generated frames; use a compact motion and leave at least one transparent pixel at every canvas edge." That north-only retry used `ai_freedom=100`; every other actor call remained `ai_freedom=80`. The `blade_thunder_strike` FX animation retried once with the same seed `2807` and unchanged motion prompt after the original fourth generated frame contained zero visible pixels. Neither retry was for subjective taste.

## Chen Yu

- `breathing_idle`: Identity-preserving subtle breathing idle for Chen Yu: rooted martial-artist stance, tiny chest rise, sleeve and tied-hair settling, feet planted with no travel, four clean readable pixel-art poses, preserve the exact face, indigo robe, belt, boots, proportions and transparent background.
- `basic_attack`: Identity-preserving basic unarmed attack for Chen Yu: compact guarded stance, one short straight punch, clear extension and recovery, feet mostly planted, no energy effect and no weapon; preserve exact face, indigo robe, tied hair, belt, boots, proportions and transparent background.
- `hit`: Identity-preserving hit reaction for Chen Yu: torso jolts backward, forearms rise defensively, one controlled stagger and recovery, no attacker, no blood, no weapon and no energy effect; preserve exact face, indigo robe, tied hair, belt, boots, proportions and transparent background.
- `down`: Identity-preserving non-gory down action for Chen Yu: knees buckle and body settles to the ground in a readable defeated pose, no attacker, no blood, no weapon and no energy effect; preserve exact face, indigo robe, tied hair, belt, boots, proportions and transparent background.
- `fist_sweeping_arc`: Identity-preserving technique body motion for Chen Yu, fist_sweeping_arc: sink low, pivot through hips, execute a very wide horizontal sweeping forearm-and-fist arc with an extended silhouette, then follow through; unarmed body motion only, no external FX; preserve exact indigo-robed identity and transparent background.
- `palm_cold_wave`: Identity-preserving technique body motion for Chen Yu, palm_cold_wave: draw both open palms to the ribs, step into a broad double-palm thrust, sleeves flare symmetrically, then recoil into guard; distinctly two-palmed and upright, no external FX; preserve exact indigo-robed identity and transparent background.
- `hidden_knife_flight`: Identity-preserving technique body motion for Chen Yu, hidden_knife_flight: twist one shoulder, flick one hand sharply from the sleeve in a concealed throwing gesture, opposite arm counterbalances, finish with a long narrow follow-through; body motion only with no projectile or FX; preserve exact indigo-robed identity and transparent background.
- `blade_wind_cleave`: Identity-preserving technique body motion for Chen Yu, blade_wind_cleave: draw a single compact Chinese dao, take a broad lateral step and carve a powerful waist-height crescent cleave with long sideways silhouette and trailing robe, then brace; no external FX; preserve exact face, indigo robe and transparent background.
- `blade_pudao_chop`: Identity-preserving technique body motion for Chen Yu, blade_pudao_chop: grip a practical long-handled pudao in both hands, raise it fully overhead for a tall narrow silhouette, drive one heavy vertical chop down, and finish low; no external FX; preserve exact face, indigo robe and transparent background.
- `fist_thunder_pulse`: Identity-preserving technique body motion for Chen Yu, fist_thunder_pulse: compress both fists close to the chest, stamp into a low square stance, then punch both fists outward in a short explosive radial pulse pose; unarmed body motion only, no external FX; preserve exact indigo-robed identity and transparent background.
- `blade_thunder_strike`: Identity-preserving technique body motion for Chen Yu, blade_thunder_strike: lift a compact Chinese dao high over one shoulder, spring into a long diagonal step and snap a steep diagonal thunder-fast strike, ending with blade low across the body; no external FX; preserve exact face, indigo robe and transparent background.

## A-He

- `basic_attack`: Identity-preserving basic unarmed attack for A-He: agile young tea-shed worker makes a quick close-range palm jab from a short practical guard and recovers, no weapon and no external FX; preserve exact warm ochre short jacket, apron, compact hair knot, face, proportions and transparent background.
- `hit`: Identity-preserving hit reaction for A-He: shoulders twist, one foot skids back, forearms shield the face, then settle, no attacker, no blood, no weapon and no external FX; preserve exact warm ochre short jacket, apron, compact hair knot, face, proportions and transparent background.
- `down`: Identity-preserving non-gory down action for A-He: balance breaks, knees fold and the young worker settles sideways to the ground, no attacker, no blood and no external FX; preserve exact warm ochre short jacket, apron, compact hair knot, face, proportions and transparent background.

## Shen Shuoshu

- `basic_attack`: Identity-preserving basic unarmed attack for Shen Shuoshu: older lean storyteller uses a restrained close-range sleeve-backed palm strike, one narrow step and dignified recovery, no weapon and no external FX; preserve exact grey moustache, scholar knot, long charcoal/deep-teal robe, face, proportions and transparent background.
- `hit`: Identity-preserving hit reaction for Shen Shuoshu: long-robed older storyteller recoils with a narrow stagger, one sleeve crosses the torso and the other steadies him, no attacker, no blood, no weapon and no external FX; preserve exact grey moustache, scholar knot, charcoal/deep-teal robe, face, proportions and transparent background.
- `down`: Identity-preserving non-gory down action for Shen Shuoshu: the older storyteller's knees give way and his long robe pools as he settles carefully to the ground, no attacker, no blood and no external FX; preserve exact grey moustache, scholar knot, charcoal/deep-teal robe, face, proportions and transparent background.

## FX base and motion prompts

- `fist_sweeping_arc`, seeds `2701/2801`: broad ochre-white horizontal crescent shock arc, thick near source and feathering into three broken wind hooks; animate clockwise expansion and hooked dissipation.
- `palm_cold_wave`, seeds `2702/2802`: layered pale-cyan double fan pressure front with angular frost motes and hollow center; animate fan bloom, shard flare and center collapse.
- `hidden_knife_flight`, seeds `2703/2803`: three slim silver leaf-shaped knife streaks in a narrow staggered fan, each with a different tapered trail; animate sequential launch and clean exit.
- `blade_wind_cleave`, seeds `2704/2804`: tall pale-jade asymmetrical scything wind blade with split feathered crest and one broken wake; animate narrow rise, broad bend and wake fracture.
- `blade_pudao_chop`, seeds `2705/2805`: heavy amber-red downward wedge impact with a dark central split, two square dust bursts and short ground crack; animate descent, compression and dust separation.
- `fist_thunder_pulse`, seeds `2706/2806`: compact violet-white radial thunder pulse formed from concentric broken rings and four short orthogonal sparks; animate ring expansion and alternating spark ignition.
- `blade_thunder_strike`, seeds `2707/2807`: steep diagonal gold-violet lightning slash made from one jagged bolt wrapped around a thin saber trail with forked terminal sparks; animate diagonal travel and forked discharge.

All FX are `64x64`, transparent, four generated motion frames; no actor, scenery, words, damage numbers, or report semantics.

## Obstacle prompts

- `market_mud`, seed `2901`: irregular high-top-down Qinghe market mud patch, dark umber wet center, ochre rim, two shallow cart ruts and a few footprint divots, organic transparent edge.
- `west_gate_post`, seed `2902`: compact high-top-down late-imperial west gate post, weathered grey stone plinth and square dark timber column with one iron band, isolated on transparency.
- `east_market_cart`, seed `2903`: small high-top-down Qinghe wooden handcart angled slightly east, two visible spoked wheels, empty plank bed, rope loop, worn warm-brown wood, isolated on transparency.
- `tea_counter`, seed `2904`: high-top-down east-teahouse wooden serving counter region, dark worn planks, pale stone kettle rest and one inset shelf edge, compact square composition, isolated on transparency.
- `teahouse_partition_upper`, seed `2905`: high-top-down northern segment of a modest teahouse partition, vertical walnut lattice, capped top rail and intact faded cream paper panels, isolated on transparency.
- `teahouse_partition_lower`, seed `2906`: high-top-down southern continuation of the same modest partition, vertical walnut lattice, heavier base rail and one small torn faded-paper corner, isolated on transparency and visibly distinct from the upper segment.
- `east_tea_table`, seed `2907`: high-top-down square low tea table in worn dark-red wood, four corner legs visible, small clay teapot and two cups arranged asymmetrically, isolated on transparency.

All obstacle regions are `32x32`, transparent source candidates. Their art never claims or defines traversal, collision, path cost, navigation, cover, chokepoint, or use-cell authority.
