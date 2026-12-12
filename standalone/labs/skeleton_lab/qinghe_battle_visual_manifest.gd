class_name QingheBattleVisualManifest
extends RefCounted
## Closed, exact-byte admission for the report-only Qinghe battle visual pack.
## Validation is atomic: callers receive the complete catalog or no new asset.

const SCHEMA_VERSION := 2
const CLASSIFICATION := "RUNTIME_BATTLE_VISUAL_ADMISSION"
const CONSUMER := "QINGHE_REPORT_ONLY_BATTLE_VISUAL_RUNTIME_CONSUMER"
const SOURCE_COMMIT := "317a810f15dffd1a1e9f713fc30f674a9d537bc5"
const SOURCE_TREE := "2e54844b6430fabdb45b703608609cf8da9c5691"
const REPORT_SCHEMA_VERSION := 3
const ARENA_SCHEMA_VERSION := 2
const RUNTIME_BINDING := "ADMITTED"
const HUMAN_ACCEPTANCE := "NOT_RUN"
const ASSET_ROOT := "res://labs/skeleton_lab/assets/qinghe_battle_runtime_v1/"
const MANIFEST_PATH := ASSET_ROOT + "manifest.json"
const MANIFEST_SHA256 := "fe0d60d3d1c054e4710d54da215cb9324e3a02f3201d43c9579972e72a289a43"
const MANIFEST_BYTES := 56281
const PROVENANCE_ID := "prov.qinghe_battle_runtime_v1"
const LICENSE_DECISION := "PROJECT_INTERNAL_RUNTIME_USE_APPROVED_DISTRIBUTION_NOT_CLEARED"
const DECISION_QUESTION := "May these exact hashed, losslessly derived atlas bytes be used by QINGHE_REPORT_ONLY_BATTLE_VISUAL_RUNTIME_CONSUMER for project-internal report playback while preserving all source-review limits and canonical authority boundaries?"
const STOP_LINE := "Reject the whole pack on any namespace, key, path, link, byte-count, SHA-256, dimension, import-policy, clip, identity, cue-pair, obstacle-pair, cell-map, provenance, topology, or baseline mismatch; never repair admission through pixel loss, borrowed identity/cue, art-derived tactics, canonical mutation, or evidence fabrication."

const FACINGS: PackedStringArray = ["south", "west", "east", "north"]
const ACTOR_ROWS: PackedStringArray = [
	"idle", "walk", "basic_attack", "hit", "down",
	"skill_fist_sweeping_arc", "skill_palm_cold_wave",
	"skill_hidden_knife_flight", "skill_blade_wind_cleave",
	"skill_blade_pudao_chop", "skill_fist_thunder_pulse",
	"skill_blade_thunder_strike",
]
const ACTOR_IDS: PackedStringArray = [
	"npc.qinghe.chen_yu", "npc.qinghe.a_he", "npc.qinghe.shen_shuoshu",
]
const ACTOR_FILE_IDS: PackedStringArray = [
	"actor.chen_yu", "actor.a_he", "actor.shen_shuoshu",
]
const RESIDENT_CLIPS: PackedStringArray = [
	"idle", "walk", "basic_attack", "hit", "down",
]
const TECHNIQUE_PAIRS := [
	["skill.fist.hengsao_qianjun", "fist_sweeping_arc", "skill_fist_sweeping_arc", "fx_fist_sweeping_arc"],
	["skill.palm.hantan_zhang", "palm_cold_wave", "skill_palm_cold_wave", "fx_palm_cold_wave"],
	["skill.hidden_weapon.liuye_feidao", "hidden_knife_flight", "skill_hidden_knife_flight", "fx_hidden_knife_flight"],
	["skill.blade.pofeng_dao", "blade_wind_cleave", "skill_blade_wind_cleave", "fx_blade_wind_cleave"],
	["skill.blade.pudao_kan", "blade_pudao_chop", "skill_blade_pudao_chop", "fx_blade_pudao_chop"],
	["skill.fist.leiyin_quan", "fist_thunder_pulse", "skill_fist_thunder_pulse", "fx_fist_thunder_pulse"],
	["skill.blade.benlei_dao", "blade_thunder_strike", "skill_blade_thunder_strike", "fx_blade_thunder_strike"],
]
const OBSTACLE_PAIRS := [
	["topology.arena.qinghe_spatial_lane", "market_mud"],
	["topology.arena.qinghe_spatial_lane", "west_gate_post"],
	["topology.arena.qinghe_spatial_lane", "east_market_cart"],
	["topology.arena.qinghe_east_teahouse_floor_1", "tea_counter"],
	["topology.arena.qinghe_east_teahouse_floor_1", "teahouse_partition_upper"],
	["topology.arena.qinghe_east_teahouse_floor_1", "teahouse_partition_lower"],
	["topology.arena.qinghe_east_teahouse_floor_1", "east_tea_table"],
]
const SOURCE_CHAINS := [
	{
		"packet_id": "A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"provider": "PROJECT_ORIGINAL_CODE_NATIVE",
		"provider_terms_url": "",
		"license_decision": "PROJECT_INTERNAL_RUNTIME_USE_APPROVED_DISTRIBUTION_NOT_CLEARED",
		"selected_scope": "Chen Yu and A-He idle/walk only",
		"evidence": [
			{
				"role": "source_manifest",
				"sha256": "58d338d4a0a9a022bb3320d8b9bc86fd5a9bb0605ad09856e766d206b2e6a541",
				"byte_count": 31387
			},
			{
				"role": "technical_review",
				"sha256": "47fc86d685b6530a82045f2a3a1d90786121b9af18403ffd2fbbbbb12700b3c5",
				"byte_count": 4974
			},
			{
				"role": "native_visual_review",
				"sha256": "99256f8b1751b671b6ece9da970e7f2eef7e2281abb17635bda534a7f94cc5f3",
				"byte_count": 1127
			},
			{
				"role": "root_source_consumption",
				"sha256": "600895f704783f2e381358493f6e3ce94e159d1e080db56200ddcd19907ec658",
				"byte_count": 56449
			},
			{
				"role": "root_technical_consumption",
				"sha256": "2213c7f80a48d1cd56487965e7d0af0712db6fb2cf03a007933692c24993b5f5",
				"byte_count": 9018
			},
			{
				"role": "root_visual_consumption",
				"sha256": "9a9f964e7808f6621ebc9188ae2d484c131d6778f7b60db8e2be8472c9c9525f",
				"byte_count": 1850
			},
			{
				"role": "bounded_source_acceptance",
				"sha256": "1e6806f2af5faafeecbfc6c240fcd400b2ff2b40db881917fea04556dabc639d",
				"byte_count": 2812
			},
			{
				"role": "coordinator_handoff",
				"sha256": "e449b6d64413b7b51e0a929dba4c057aa36c0f05814c2cbdd9576f05b39bc37c",
				"byte_count": 2128
			}
		]
	},
	{
		"packet_id": "A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"provider": "PROJECT_ORIGINAL_CODE_NATIVE",
		"provider_terms_url": "",
		"license_decision": "PROJECT_INTERNAL_RUNTIME_USE_APPROVED_DISTRIBUTION_NOT_CLEARED",
		"selected_scope": "Chen Yu and A-He basic_attack/hit/down only; accepted R1",
		"evidence": [
			{
				"role": "source_manifest",
				"sha256": "570136297cdc8fbb2e98804ee65f191bd397b684f273357e1a38c6ae7b404a1f",
				"byte_count": 50729
			},
			{
				"role": "technical_review",
				"sha256": "0f38ad64b38f5a36249d75e8f66c37f86ec5fe86fa26802f636ed7c3505b784d",
				"byte_count": 8039
			},
			{
				"role": "native_visual_review",
				"sha256": "ca7596299f04f5d771081578b6ecbf25b72b896d0603991c43328b766d0880d0",
				"byte_count": 1360
			},
			{
				"role": "root_source_consumption",
				"sha256": "9f19bf80ec13dedbe989e090c5e8d3afa49c82efef17edc9d9b80db1a0fe6dd3",
				"byte_count": 92617
			},
			{
				"role": "root_technical_consumption",
				"sha256": "14561acfa8809f1fa6d39c0e4ea3b25f787f69d8e0c9805ff0186391b0e69775",
				"byte_count": 14616
			},
			{
				"role": "root_visual_consumption",
				"sha256": "5aef60fc598731c1322fda6ab97967e39fc58ea390ea232fef548a6abd17e2fe",
				"byte_count": 1882
			},
			{
				"role": "bounded_source_acceptance",
				"sha256": "ee25f83bfe62f7c7aa2b58a2dd220e36b1114415f7257da35737ee1f3ed9b819",
				"byte_count": 6224
			},
			{
				"role": "coordinator_handoff",
				"sha256": "1cc609ca7c7a9a9353edbeefa811c22a0d09007a36cf2b8dc66efeaf6ef0e4bd",
				"byte_count": 9911
			}
		]
	},
	{
		"packet_id": "A58_ORIGINAL_SHEN_BODY_SOURCE",
		"provider": "PROJECT_ORIGINAL_CODE_NATIVE",
		"provider_terms_url": "",
		"license_decision": "PROJECT_INTERNAL_RUNTIME_USE_APPROVED_DISTRIBUTION_NOT_CLEARED",
		"selected_scope": "Shen Shuoshu idle/walk/basic_attack/hit/down only",
		"evidence": [
			{
				"role": "source_manifest",
				"sha256": "702d986bf559ff18bb3d6d59a9f640345d174da6e5e1e4d7cbbc24a4061acaf6",
				"byte_count": 52393
			},
			{
				"role": "technical_review",
				"sha256": "373d8d35f11a14e16f4b6d887bdb0ad5557e985cfab212f8fbd8385c108439eb",
				"byte_count": 7062
			},
			{
				"role": "native_visual_review",
				"sha256": "4909801282347c6b319f425ecf027716d939185ae48846f82e624ed2750742f9",
				"byte_count": 1619
			},
			{
				"role": "root_source_consumption",
				"sha256": "33dd9eb570f1731533fd2374898cc376c2ee0650afab65afdc974972f705bab1",
				"byte_count": 95215
			},
			{
				"role": "root_technical_consumption",
				"sha256": "5d1a1012d477cb611997b0f14bdd2e24811ed1f2f9fe484a0078c11619618934",
				"byte_count": 12197
			},
			{
				"role": "root_visual_consumption",
				"sha256": "3619c8e74257e5a4414e5ae9ff1b4bf05bfbaed575e29ea0e667ab37b3ff55ad",
				"byte_count": 2428
			},
			{
				"role": "bounded_source_acceptance",
				"sha256": "169e593e45aaa68f5fdc5d4397090069aa2a8e0a1acf6381b6cc494e31da5dc7",
				"byte_count": 8672
			},
			{
				"role": "coordinator_handoff",
				"sha256": "5253cff2c44502fc6ebe1eaa2bc996afda93ae2bcc57dd42fe525380eee03dcb",
				"byte_count": 10616
			}
		]
	},
	{
		"packet_id": "A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"provider": "PROJECT_ORIGINAL_CODE_NATIVE",
		"provider_terms_url": "",
		"license_decision": "PROJECT_INTERNAL_RUNTIME_USE_APPROVED_DISTRIBUTION_NOT_CLEARED",
		"selected_scope": "Chen Yu seven technique body groups and corresponding seven FX groups only; accepted R1",
		"evidence": [
			{
				"role": "source_manifest",
				"sha256": "f1381c62ceea73574fac9733e157739dbcef6edf066dcfda760d1c37d0ddfdd6",
				"byte_count": 80175
			},
			{
				"role": "technical_review",
				"sha256": "1c52e2a12e45e49ba615039dd3a28baa76381a4787719fa579c5db341652ffee",
				"byte_count": 10719
			},
			{
				"role": "native_visual_review",
				"sha256": "675753b427655879fbd1e50bfcc0d4ac4acc61213403db33371deedb6f549882",
				"byte_count": 1830
			},
			{
				"role": "root_source_consumption",
				"sha256": "6b2120bfa51a4183bda82b002a8c75e6c6e0e840b6f533446577466638149e94",
				"byte_count": 147232
			},
			{
				"role": "root_technical_consumption",
				"sha256": "4babcc37db0f6d2ce283cf35001829ccefb85d2e57df64d02d0dcb409f36817d",
				"byte_count": 19124
			},
			{
				"role": "root_visual_consumption",
				"sha256": "58e53d8b96eafeb05b7aff74883554e82cea722d86bd42e67a80a0c55c2c9342",
				"byte_count": 2443
			},
			{
				"role": "bounded_source_acceptance",
				"sha256": "004e582909ca02c5ddf555c7d5407ca41a3d9d05031b78a3566bacc268a34a4f",
				"byte_count": 11831
			},
			{
				"role": "coordinator_handoff",
				"sha256": "0776e585d64c0527420ca0f4be761b7401690f5d6c6457cfbe34288f82c4be93",
				"byte_count": 11470
			}
		]
	},
	{
		"packet_id": "A27_QINGHE_BATTLE_ACTION_SOURCE_V1",
		"provider": "PixelLab through the configured authenticated subscription",
		"provider_terms_url": "https://pixellab.ai/termsofservice",
		"license_decision": "PROJECT_INTERNAL_RUNTIME_USE_APPROVED_DISTRIBUTION_NOT_CLEARED",
		"selected_scope": "Only seven retained 32x32 obstacle cells; no old actor or FX pixels",
		"evidence": [
			{
				"role": "source_manifest",
				"sha256": "bbb2111080999d10172b01bff7e154653750829d1729168e2d37ee89bdf19f3b",
				"byte_count": 94896
			},
			{
				"role": "technical_review",
				"sha256": "67558f86fbc18d133df4da6a6984a54dcd82f618f774e5b98b09461d20c5cdb4",
				"byte_count": 2093
			},
			{
				"role": "root_consumption",
				"sha256": "a88a8db95fb0cfed696f8fce40bedff9597d7f116127452a2269e1267d05665e",
				"byte_count": 1405
			},
			{
				"role": "process_release",
				"sha256": "77c516f168b5aec3f7aecac028e5b3eeba97ea5b498727a0d32765ebdf5b5cf3",
				"byte_count": 10395
			},
			{
				"role": "reader_release",
				"sha256": "16dbb1ecd84738e61e6e3d88175f518f402938146ee53507003cb2f3ae182f82",
				"byte_count": 1974
			}
		]
	}
]
const REJECTED_ATTEMPTS: PackedStringArray = [
	"A57_BASIC_ACTION_V1_SUPERSEDED_BY_ACCEPTED_R1",
	"A59_CHEN_SKILL_V1_VISUAL_HOLD_SUPERSEDED_ONLY_BY_ACCEPTED_R1"
]

const TOP_KEYS: PackedStringArray = [
	"schema_version", "classification", "consumer", "source_commit", "source_tree",
	"report_schema_version", "arena_schema_version", "runtime_binding",
	"HUMAN_ACCEPTANCE", "files", "actors", "cue_bindings", "obstacle_bindings",
	"provenance",
]
const FILE_KEYS: PackedStringArray = [
	"id", "path", "sha256", "byte_count", "media_type", "classification",
	"source_id", "provenance_id", "license_decision", "width", "height",
]
const ACTOR_KEYS: PackedStringArray = [
	"character_id", "file_id", "frame_size", "pivot", "facings", "clips",
]
const CLIP_KEYS: PackedStringArray = [
	"id", "row", "fps", "loop", "facings", "ordered_frame_rgba_sha256",
]
const CLIP_FACING_KEYS: PackedStringArray = [
	"facing", "frames", "ordered_frame_rgba_sha256",
]
const CUE_KEYS: PackedStringArray = [
	"skill_id", "animation_cue", "actor_character_id", "body_clip_id",
	"body_ordered_frame_rgba_sha256", "fx_file_id", "fx_clip_id", "fx_row",
	"fx_frames", "fx_fps", "fx_loop", "fx_ordered_frame_rgba_sha256",
]
const OBSTACLE_KEYS: PackedStringArray = [
	"topology_id", "obstacle_key", "file_id", "region",
]
const PROVENANCE_KEYS: PackedStringArray = [
	"provenance_id", "source_chains", "provider", "provider_terms_url",
	"license_decision", "license_limitations", "atlas_map_file_id",
	"provenance_file_id", "decision_question", "stop_line",
	"rejected_attempts_excluded", "transform_algorithm",
]
const SOURCE_CHAIN_KEYS: PackedStringArray = [
	"packet_id",
	"provider",
	"provider_terms_url",
	"license_decision",
	"selected_scope",
	"evidence"
]
const MAP_TOP_KEYS: PackedStringArray = [
	"schema_version", "classification", "hash_algorithm", "transform_algorithm",
	"source_packets", "atlases", "cells",
]
const MAP_SOURCE_KEYS: PackedStringArray = ["source_packet", "source_manifest_sha256"]
const MAP_ATLAS_KEYS: PackedStringArray = [
	"file_id", "path", "width", "height", "png_sha256", "bytes", "rgba_sha256",
]
const MAP_CELL_KEYS: PackedStringArray = [
	"atlas_file_id", "kind", "character_id", "clip_id", "facing", "frame_index",
	"source_packet", "source_path", "source_png_sha256", "source_rgba_sha256",
	"translation", "destination_rect", "destination_rgba_sha256",
]

const EXPECTED_PATH_BY_ID := {
	"receipt.atlas_map": ASSET_ROOT + "ATLAS_MAP.json",
	"receipt.provenance": ASSET_ROOT + "PROVENANCE.md",
	"actor.chen_yu": ASSET_ROOT + "actors/chen_yu.png",
	"import.actor.chen_yu": ASSET_ROOT + "actors/chen_yu.png.import",
	"actor.a_he": ASSET_ROOT + "actors/a_he.png",
	"import.actor.a_he": ASSET_ROOT + "actors/a_he.png.import",
	"actor.shen_shuoshu": ASSET_ROOT + "actors/shen_shuoshu.png",
	"import.actor.shen_shuoshu": ASSET_ROOT + "actors/shen_shuoshu.png.import",
	"fx.skill_cues": ASSET_ROOT + "fx/skill_cues.png",
	"import.fx.skill_cues": ASSET_ROOT + "fx/skill_cues.png.import",
	"environment.obstacles": ASSET_ROOT + "environment/obstacles.png",
	"import.environment.obstacles": ASSET_ROOT + "environment/obstacles.png.import",
}
const EXPECTED_SHA_BY_ID := {
	"receipt.atlas_map": "9e3a523d15e6c9c9eb9524d4e53683ceff3100654feb520c537bea599442be38",
	"receipt.provenance": "b1854e6dfa9d7da0099e912a511b420875d83260d59f4028b6052ab0b96ee83d",
	"actor.chen_yu": "510761e7ea718269e553c40f6520e69563709391d3fc5e7c3083502fb32d88f2",
	"import.actor.chen_yu": "0467574457f7d2f20deb9b4b5d4fa3029aef7128d6007c49ff60abf7ba002bd6",
	"actor.a_he": "e67dbd1b08fd1168c1f6734f8e369282ac61204b4aad43f819861d8f34a1bf1f",
	"import.actor.a_he": "be11fcebd1ebff313e61aa6f1afbfdf48484e9779dd3fd920475e5d60e086888",
	"actor.shen_shuoshu": "f5be8b20f646042608c11783ca5d93724308c72966ecec5453b58287d2086dd5",
	"import.actor.shen_shuoshu": "7f19d6e6ec4dadc602e28c82519f3bfd350d42e7fa9602d4d764fecaac1c8697",
	"fx.skill_cues": "47bfb4b2b1b44b5a60c33b311dada3f1345f030820a725459763d969c2a0a72b",
	"import.fx.skill_cues": "e26aa9c56d97ab1b34fa7f06ce3094a79572ca668cf2ba20005a2c3a0323dad1",
	"environment.obstacles": "5e2c215a38cd27c8f99c52704ffbc1bb97ded29a8713e4316790265a5651bd35",
	"import.environment.obstacles": "cb29b720d9ec618bb919762bcf8da56e08c3b0fc3f9c3d657a37ff2b43dd7c43"
}
const EXPECTED_BYTES_BY_ID := {
	"receipt.atlas_map": 278423,
	"receipt.provenance": 7627,
	"actor.chen_yu": 37992,
	"import.actor.chen_yu": 981,
	"actor.a_he": 11391,
	"import.actor.a_he": 972,
	"actor.shen_shuoshu": 12291,
	"import.actor.shen_shuoshu": 997,
	"fx.skill_cues": 4478,
	"import.fx.skill_cues": 987,
	"environment.obstacles": 8395,
	"import.environment.obstacles": 993
}
const EXPECTED_IMAGE_SIZE_BY_ID := {
	"actor.chen_yu": [768, 576],
	"actor.a_he": [768, 576],
	"actor.shen_shuoshu": [768, 576],
	"fx.skill_cues": [256, 448],
	"environment.obstacles": [224, 32],
}

const EVIDENCE_KEYS: PackedStringArray = ["role", "sha256", "byte_count"]
const EXPECTED_SOURCE_ID_BY_FILE := {
	"receipt.atlas_map": "A60_MIXED_FIVE_SOURCE_RECEIPTS",
	"receipt.provenance": "A60_MIXED_FIVE_SOURCE_RECEIPTS",
	"actor.chen_yu": "A60_ORIGINAL_CHEN_COMPOSITE",
	"import.actor.chen_yu": "A60_ORIGINAL_CHEN_COMPOSITE",
	"actor.a_he": "A60_ORIGINAL_A_HE_COMPOSITE",
	"import.actor.a_he": "A60_ORIGINAL_A_HE_COMPOSITE",
	"actor.shen_shuoshu": "A58_ORIGINAL_SHEN_BODY_SOURCE",
	"import.actor.shen_shuoshu": "A58_ORIGINAL_SHEN_BODY_SOURCE",
	"fx.skill_cues": "A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
	"import.fx.skill_cues": "A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
	"environment.obstacles": "A27_QINGHE_BATTLE_ACTION_SOURCE_V1",
	"import.environment.obstacles": "A27_QINGHE_BATTLE_ACTION_SOURCE_V1"
}
const EXPECTED_CELL_SOURCE_BY_DEST := {
	"actor.chen_yu:0:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_south_00.png",
		"59a0184c722fe136930fe66b22fe558896a59f0ddf295479e1b5952eae78a8d7",
		"8d244a5a9e2e4b37542e522222985c59c46991cd69497d74ca2b6b6cbecb8adc"
	],
	"actor.chen_yu:48:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_south_01.png",
		"fdc10ea23557478300131b9c80598d40cfc033fcc1b93e061acaeb5cc817f264",
		"a07069be116e9a4b0f064c72c12ad137699a687fe293b6a68f3745978e26cb90"
	],
	"actor.chen_yu:96:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_south_02.png",
		"bbb72637e6c7fcbf5b62d46c7085e2e734db6c774fbfc3d6eff43da87ee0d0fc",
		"e1c481d809c653fd3f0f4eea971d684afc16d701d132f2e54837581e2a2139a4"
	],
	"actor.chen_yu:144:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_south_03.png",
		"59a0184c722fe136930fe66b22fe558896a59f0ddf295479e1b5952eae78a8d7",
		"8d244a5a9e2e4b37542e522222985c59c46991cd69497d74ca2b6b6cbecb8adc"
	],
	"actor.chen_yu:192:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_west_00.png",
		"ee76178505524c0e35a6a88c3e2d162925da5e01e8d7e900a1fbebe15bfcb315",
		"9cc20c6412e9a2b4bffb41223626f92d6043d46a881d6a12b48ae5873cddeada"
	],
	"actor.chen_yu:240:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_west_01.png",
		"831322d068d03ae3c9de2151f5eedfa65a047008ea6759ef05089156e57dab21",
		"5bce52ee8a4ea4db3adf2a960427f3e96a19b4895348e747deb3c595752fccb2"
	],
	"actor.chen_yu:288:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_west_02.png",
		"788ebb14fe4cb15e07a7b65c76989a9e9462ef9d4a6ecbece9d846e0abca88af",
		"bfce63f5e482fa30d3a4cce98289f878563f229240c8d29ec59fe535261af16a"
	],
	"actor.chen_yu:336:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_west_03.png",
		"ee76178505524c0e35a6a88c3e2d162925da5e01e8d7e900a1fbebe15bfcb315",
		"9cc20c6412e9a2b4bffb41223626f92d6043d46a881d6a12b48ae5873cddeada"
	],
	"actor.chen_yu:384:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_east_00.png",
		"c47d7d9cf347e4eba8c1eb8567631616e102bfc2beae36292d3c59a4c9b0256a",
		"0cd8f30b131b7e8d561fccd91e31c6bf845af6c97ef428dfe6cb825e6fbf56bc"
	],
	"actor.chen_yu:432:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_east_01.png",
		"8ecb88d7253c8be50fe1c42a50f1ef3705063fa659911c4a6ec2b3a09c0c4eb3",
		"bead226e64ec52ba207c6cef923632703da12a26c85e22d69569359893a6e6ac"
	],
	"actor.chen_yu:480:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_east_02.png",
		"e59d14eb796b405a5d99d7630e1f924ce95125f6f1dd97196400486befb24391",
		"5552c4aa38821447c9061ec1438e6b55cd5c2528a80dd8f6d5b364b6c9693519"
	],
	"actor.chen_yu:528:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_east_03.png",
		"c47d7d9cf347e4eba8c1eb8567631616e102bfc2beae36292d3c59a4c9b0256a",
		"0cd8f30b131b7e8d561fccd91e31c6bf845af6c97ef428dfe6cb825e6fbf56bc"
	],
	"actor.chen_yu:576:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_north_00.png",
		"06679aa808fb466694aefb57bba9e5e70c5a33216c998447e4b4965a1a3de96c",
		"285d5a965081a536b48fcfd097aa44372513e538aa7c2718ef66124c08dc1956"
	],
	"actor.chen_yu:624:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_north_01.png",
		"e58a0fb04473c84fa4e6d3535015eb7f32fc2bda2f57177bb045d123c9b4cd87",
		"97eb1dab72ac85e8b5707086d2a4918f0dd3cc38d9c8efc645ed70706796fc65"
	],
	"actor.chen_yu:672:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_north_02.png",
		"2aec07b0b9addaa2d4076f49a6760c617a088ec7d20a57cad88d6cadcdf72793",
		"c732c477b2ed0b1d5f84b23dd29a2394a333c47e55df8423fe24836e0dd50339"
	],
	"actor.chen_yu:720:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/idle_north_03.png",
		"06679aa808fb466694aefb57bba9e5e70c5a33216c998447e4b4965a1a3de96c",
		"285d5a965081a536b48fcfd097aa44372513e538aa7c2718ef66124c08dc1956"
	],
	"actor.chen_yu:0:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_south_00.png",
		"789074a4c464da9c5b962b872475a67d6a79643a0a32d8f27f539181ae0e0252",
		"cfe8f00a7b30866ae475c24a5ab8f2a4c4965dc794de2ed10584d873052de24a"
	],
	"actor.chen_yu:48:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_south_01.png",
		"5d17a534375dd9b9b59b2c9959fe8345866dbec2e28e8d0bdd4ccdfea6b8ff95",
		"560d945f415b7ec49e8bec79e49d28d370658990c40368e281cff58390a237ca"
	],
	"actor.chen_yu:96:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_south_02.png",
		"746674943c165a8a6c2140331e6a3d7030b3a366d5aaf800fad86ad3f7a61f1e",
		"ff858b377b4a3ece24600b10630e426f75dc27b3e724229ceb478b50fdde06ef"
	],
	"actor.chen_yu:144:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_south_03.png",
		"1e0ec0b9a879d68a500b24dea4c16f6ff600da9993abbb73daa38bce339ccd8b",
		"55a340c6a096b7883c4d96ffc64102d366b5df71579df149d65b1d0966f1a080"
	],
	"actor.chen_yu:192:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_west_00.png",
		"e1708f84843c6020376ccf4d05bfd38d126b12463d7a64edc0edbbfa48177dd7",
		"a3b50bd9fc5362363e2485644e13b1f79dce31d62ec7e2b275af83203230f076"
	],
	"actor.chen_yu:240:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_west_01.png",
		"2421b32828960510b4028d2c9cfff13e5e437269218e20ec9a53e5aed8bed4ac",
		"86e3afa49de3152bc3612d46b75b4060816c5562c80304ad0cd760e8d5e3247e"
	],
	"actor.chen_yu:288:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_west_02.png",
		"61d093c9496d395d4ce92eaca0ba10b23ad59a4aedab4503a28b642e9d32b219",
		"17eb18cc563af56165436e2b06e51114483db1cff025b57037c6374c8590295c"
	],
	"actor.chen_yu:336:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_west_03.png",
		"771b88e8312625f52f0bede1b270eea17243e9487713fc1aa958c36cebddfece",
		"4c73f59adb73cda5cd0a1d7a7f406843ce6f6e0bd50c24b6a3cc63be64df9adc"
	],
	"actor.chen_yu:384:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_east_00.png",
		"15aa0addfaaf944cd6c2e4cfca822c1cf0901b2d3fbd9d64dae005852e3e0e19",
		"c1ffa203b71f9f1fefe755c21ec594245427d84a3581946508d676a889714c8f"
	],
	"actor.chen_yu:432:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_east_01.png",
		"1bac35116ab4c87080bab3bba3ca57bc72fac1258b0964a0e2d6136402b81bec",
		"10273dc2515d41717cc67929313d217fa64d2954ce45252215327b2f921d9c0b"
	],
	"actor.chen_yu:480:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_east_02.png",
		"5dc67a675f8f114b177ef3282d1c7485940e952bc142b07a65e29ca0d1311c0f",
		"82001ec5d7ac9bfb2682fc4a9b95b54c9bc905eafb5136e2ddb521a5b70df1be"
	],
	"actor.chen_yu:528:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_east_03.png",
		"f5647d37d3e069f0fa6ca68fe029a5a78336810b537d2955ea7d59ee2fa33228",
		"9917c73e8fdb155a3f59f1b07a8c2570a9f21ba890d679060c262bb345d98c8a"
	],
	"actor.chen_yu:576:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_north_00.png",
		"2a7d872cc9b753369d36eba24b0abffac411289de7f37e4fa0b429bf89b80c6d",
		"c57a86a8b5dca618c73c05851ebb0bff159b031cdae462180f752347fe69a00f"
	],
	"actor.chen_yu:624:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_north_01.png",
		"b4ed06150b18b92c2fa21615b83fb7e8fde626914e1f4e916efa4a7cf8a7c169",
		"cb3d02298639e236161cbf5b1463f2375dbd39fbfa64902e5caa5cc41ee02922"
	],
	"actor.chen_yu:672:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_north_02.png",
		"cd27399c2a0b3c40a2eee28fa52c004181d42258abf74f7699967437dcdfd870",
		"45d595522cb4d3996a4ce5f073cd1ccfdaab765e058829d4e0e9ae57ba0686a5"
	],
	"actor.chen_yu:720:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/chen_yu/walk_north_03.png",
		"1a3471443bdb4f025b34f50a84ac4f6414d48f6af53a34a87474f547c66c2cfe",
		"99402bd93f527e8cf4b7d95cf4bfa23156b40b2dafe779bb55e5902a06112c4e"
	],
	"actor.chen_yu:0:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_south_00.png",
		"63d51a99d7c439203489da4964e8334a300d82ebe3e22c0d32e3391708cef46b",
		"2780cc620c08aa89766c4e8ff2d9f2db09ff79e2e0118c1be1c837a6ee32e3d9"
	],
	"actor.chen_yu:48:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_south_01.png",
		"2c64ad2829885707bcc82995b0b3baf216adc30f225754767021ab92eaea688a",
		"c23ed5ce2d87a161e3d396b632178e6c870fc39a693b130109f55bf8f99e7853"
	],
	"actor.chen_yu:96:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_south_02.png",
		"c034715ac79a9a682c2d565b9e77a1dfb11f1f2ceea932078c607df3d6d2920a",
		"4092d6ecac60d2201c264e42cf486df1fde39e821efa2b345ce2885d0c30f6f3"
	],
	"actor.chen_yu:144:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_south_03.png",
		"a16a6d36f3f9e9fc96ca68be635f3ee5b001999208fbba1fa9a7af033391742e",
		"b1221e2e6f3f0ebc67eef0b86df47f3d570b38fd87f6beefb8a2ab09dd06a095"
	],
	"actor.chen_yu:192:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_west_00.png",
		"ec132a53f1bf986faeac4c43d2df4cff1c63036125e85e41ff7c69956d15c87d",
		"9e254fc781f2a38c8fc9fb4d6c7ba577d5f9c52992184ddfc3c78a89dbc1acdd"
	],
	"actor.chen_yu:240:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_west_01.png",
		"03f1aafa51967916533d2a0773119209911ed07fa32b014e0e8f5a84f819af6c",
		"c10b770a5b10716ae5a4ea4262df9650b8f388dcb733c603472214cd3be2049d"
	],
	"actor.chen_yu:288:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_west_02.png",
		"d64275d1a9229880ff1ce782040e82dc4697b573af4e76406b839785a7681b1d",
		"f72f927fbe87255f04e12c55c7e227eab4fb2a46f87b57416e39589727796fe7"
	],
	"actor.chen_yu:336:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_west_03.png",
		"2246ccf123ca15a2ebb2a05a89fba6703eb7df56f81be6d1ad8ec7ad91be5865",
		"3fa0a35a69bd735cc084f23ecf350f090eef43f502b4aeb8ac05d8fd6d2aaef5"
	],
	"actor.chen_yu:384:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_east_00.png",
		"b59d53626b34f7d2f5e47135c39f02772012b0334812d90241b864f962922eba",
		"ca14767f2c17957e515ed25df9a5b4efbd7e95aee72d6a67c5dda9746f5cf5d4"
	],
	"actor.chen_yu:432:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_east_01.png",
		"24aa78ffa2d2bf90e6c3971c99eeba7882ed8525658478a15c0ec80f678df95c",
		"da2691f7fd3664ff4d518d15c55700cb5368f7489c30dd6f65109e14a2e2b405"
	],
	"actor.chen_yu:480:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_east_02.png",
		"da163557513760bf2b7b4eb61c6910624897ed13ecea8079a0d43fc0f09f0770",
		"18c212fc19721bbd96e9bab358940760611d2eeaf48d1dee208d9b392936ea35"
	],
	"actor.chen_yu:528:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_east_03.png",
		"36ce8fd5c378fd60f02dc3dc1241f109ba8fc530c89f559e5bedc7c1b5e4fa5a",
		"584f743989ef863740c8b8efd92e544a42271ce680490a7bf47f530fe241e752"
	],
	"actor.chen_yu:576:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_north_00.png",
		"a11079dee4a5db66f98bfb912eb3e2dc8d88b81c80314bb30b4ef800bd9af8ed",
		"93ea8d25eb109b7eed12627f3b4a76416a2f8eb9336d8a6f621ef9df2ca75e97"
	],
	"actor.chen_yu:624:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_north_01.png",
		"f37fc8fdd0a692207f64a1fe9a145474bfc7ef256d238407e598d8626cf7dd43",
		"372bf4c65930170e5c6a92118ad0f97449d61ec6ef0ebcc3ebd3310581fa17b4"
	],
	"actor.chen_yu:672:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_north_02.png",
		"2e995b54031a7953c241d124a3a7590e86a235973a13b93ad52120204e2c1c81",
		"3607e0202493638aa146ba903302d81f3c246f7779259880cbce0324b695be1d"
	],
	"actor.chen_yu:720:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/basic_attack_north_03.png",
		"6459ab50a663e9cdc8e9d3c96cb3872358a0bbc69e1db2e39b1fbd9b176c84f7",
		"884c3e60c773cf28a0d5e4777c834bec6dcb3fee890b2ae5dcfc083c9b61210d"
	],
	"actor.chen_yu:0:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_south_00.png",
		"781e25142bfcccab2b5ed50fb9e7a2d82244883df31cebd50272216745814081",
		"59b6b22dc1943250c5bfc597fb750cf1c0779e79b945e36b4b49a8e8c2414807"
	],
	"actor.chen_yu:48:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_south_01.png",
		"8a64879a414c37d4da4882ce86aa6a9e7b75c2c7735614a391d58af7f0ceb495",
		"8b68188578cc6376a4b9e202a4b707b349ab98a83526986fa3b044a272878d6e"
	],
	"actor.chen_yu:96:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_south_02.png",
		"781e25142bfcccab2b5ed50fb9e7a2d82244883df31cebd50272216745814081",
		"59b6b22dc1943250c5bfc597fb750cf1c0779e79b945e36b4b49a8e8c2414807"
	],
	"actor.chen_yu:144:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_south_03.png",
		"89ec3e8eb2cfa76a130428f7b8d701a2ffdeff04c43d770e3bf0c498cfda9d41",
		"0478c85465f9a495fb78a292e9454c236a49f700b0852c93d61fd173221a2234"
	],
	"actor.chen_yu:192:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_west_00.png",
		"2f7e74a917a30ef81bb40b0912797d1615283702b3b8576769aa70e6a22bbc83",
		"837d76038fb698dca019d0d7c55d1ac1ca17339db6a2858cc7365ab081f18655"
	],
	"actor.chen_yu:240:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_west_01.png",
		"072a9509c043ec3a65799b13f08808c72dd7597eee68b159f2832c9a2f0c30ed",
		"a76b111ef5207a32c18afafdf4da9ace97ad6ddb3579a2d118e8d69349541aa7"
	],
	"actor.chen_yu:288:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_west_02.png",
		"2f7e74a917a30ef81bb40b0912797d1615283702b3b8576769aa70e6a22bbc83",
		"837d76038fb698dca019d0d7c55d1ac1ca17339db6a2858cc7365ab081f18655"
	],
	"actor.chen_yu:336:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_west_03.png",
		"3e6fb1276921fc155530223ef2c308ab54c3737f95ea9490ebb08cfca89bcc0f",
		"bf62a9d5b898827ea48288e09cc56e57bb7207986d17721f24a700497ef5ce58"
	],
	"actor.chen_yu:384:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_east_00.png",
		"bcfff7ed46831a9bbd847ef7476fa4b8badcaff5f2b52a2883a16f79de1812b9",
		"2493e48f8e77294eec9da322b4bda4a2395b98d2551c48107a2db4adc820b60a"
	],
	"actor.chen_yu:432:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_east_01.png",
		"734fb390024cbbf38ecba76a599c1e062a66db52c6201d6e6459fa58a0b72899",
		"3891a350b13653bc95b34553c57c6bd42f4610110cbf7865ecb949336bcc8117"
	],
	"actor.chen_yu:480:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_east_02.png",
		"bcfff7ed46831a9bbd847ef7476fa4b8badcaff5f2b52a2883a16f79de1812b9",
		"2493e48f8e77294eec9da322b4bda4a2395b98d2551c48107a2db4adc820b60a"
	],
	"actor.chen_yu:528:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_east_03.png",
		"976fb6f4eb6efc512cbb9543e6037edef389e0eb2c718ba26b34925dc63b35c6",
		"77e5855b32a257ad50c67bc182aafe494c2369b9efb06c06652e74804ec50812"
	],
	"actor.chen_yu:576:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_north_00.png",
		"5cd606ec2f556c600c1686532d03c05415c0ee348fe8d782fe145ed381e3d092",
		"800bc3b31af2d3e0faf084063272a3516c9a90eef487f8534724c92f7c50de56"
	],
	"actor.chen_yu:624:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_north_01.png",
		"ba7b55a9e166d161711137c0372c49ac961405ccb797e1094a52b66c75e5820f",
		"509c9ad56aeee8c0dce38afcbf6dd7291f285011079f62be9e47e900e2210f73"
	],
	"actor.chen_yu:672:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_north_02.png",
		"5cd606ec2f556c600c1686532d03c05415c0ee348fe8d782fe145ed381e3d092",
		"800bc3b31af2d3e0faf084063272a3516c9a90eef487f8534724c92f7c50de56"
	],
	"actor.chen_yu:720:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/hit_north_03.png",
		"98db49d036eee77bd68bfd1196a20d29cce32898d58990e02bacd4ba35bae3e1",
		"be00a299748b52d1286841a76a49e163cb5ef6ccbbfceb85fecfca1dde837b68"
	],
	"actor.chen_yu:0:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_south_00.png",
		"e467c09cf490a9845f95a7dcd07da1f2882367dfba5748ce565cdfc6cb66d9cc",
		"2559a5cb1b0156bfeac001f125db5f40a5df250573d9c840b82e8b6daf5609e5"
	],
	"actor.chen_yu:48:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_south_01.png",
		"25e1fdb89ba31270d93684452ff15a10a5b28986ad69650d2c83ed42f9720b81",
		"4f46bf67790010671307b9a854e972c220987c544c47f2575c2aca113cff52db"
	],
	"actor.chen_yu:96:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_south_02.png",
		"55ddd3db4d91c9ea332378089e3302c92673ac1c437f6afd01ccd9de526f0e8b",
		"32b9b64e159540e610225e56378a323aa7cb753cda2af233ad6e69c9d22e8f15"
	],
	"actor.chen_yu:144:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_south_03.png",
		"88128cbb998c9d355cad53d89a689fead962154db2edc478fb90eea0d7f41875",
		"2ec433ef1d7ea1323bec9ba143c641f594d1f5de87fd2e6414253903876f0c90"
	],
	"actor.chen_yu:192:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_west_00.png",
		"dc96de791d36caa065b6e65a5971a6da8c8f9f2f2a60e45cbb352be814f250b4",
		"ba80e19647cae341729b1aae2d9a0fbb2be8bda733379e0fbe5bb1625e32bf30"
	],
	"actor.chen_yu:240:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_west_01.png",
		"01003d2493ec4060149d3e658d44cefe911e2e1d636f529f5b7b35b61c186eb0",
		"ed275a95a526ca43e51960c1a6e3e94b24269e39beafd38a33813e4db0e721fb"
	],
	"actor.chen_yu:288:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_west_02.png",
		"70e303684df28475d43dfa78132610af2a319971a875af9675d71197ea4a0e60",
		"6fb55a738fdbee812634925e5685abf4dca1aa76f8d7bafeff7f2ba18c4f557d"
	],
	"actor.chen_yu:336:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_west_03.png",
		"4be8c8689b07e16e690ef4dad977ca3d29887792b2da4e6ca78cfd5eb5eee09f",
		"0bd3e174214af3a592dbcffc8730a76dac79a8796b6fee5c6b1bbde283e2fdea"
	],
	"actor.chen_yu:384:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_east_00.png",
		"64c094068a0210982a69112d74920d33c73f41b9019c9042dda93119f5b2c3e5",
		"025f5a7ed23a20b0f0c37ad9deb8f6271d8a5bd29c9d0186421116f5ee58380a"
	],
	"actor.chen_yu:432:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_east_01.png",
		"d1065e5dfa0b5c8f5fe0c3163540ef306c99b43223bb03c73119ed3f45d878c1",
		"c7b4a6e35e3643178f75a6736269b86bd7c5d2657dcbb52d31b2735a60ef7f96"
	],
	"actor.chen_yu:480:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_east_02.png",
		"46836d3776ea4933477cbb45778a32079431d6c147873bec1e9d7bb0dee5eaf6",
		"149d5ebe91bccdf6d8c3c5ea620764647d29de59af2c8d2b38cbce2749017bb7"
	],
	"actor.chen_yu:528:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_east_03.png",
		"4ce39f926ab2d6edacbdcc8fed432c7b145ea392ecff6da9cf728f35c289c30d",
		"14830ae066453148ac5ec7c66faaa8cdd03b9829126cb8309e6356228994c648"
	],
	"actor.chen_yu:576:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_north_00.png",
		"15cc4823fc39b8ff8c0b4e81e8a84308ba9223a4bed2972000ca90ffbc68d26a",
		"2b726d0b0df3ad37c38cec61f255dd1b97f72759297c46c08f96a07f25fbb0bb"
	],
	"actor.chen_yu:624:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_north_01.png",
		"5dbd47070460d9cbf6751386284e247e3c79ce4d63d4dea853fff257bcf7d4d4",
		"231806bd8d6828a03145b808435f1898276415a118260443df3e40abf68b8366"
	],
	"actor.chen_yu:672:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_north_02.png",
		"f2488cb9dcc8d391118ca3f790dc6fe9f51423c7d784e194a1fad76cfb9c8301",
		"516c9cd4281d9308ff9d8f210b7ef57786ae93580e8f18b3135a248798040fcc"
	],
	"actor.chen_yu:720:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/chen_yu/down_north_03.png",
		"12b3b295e677c6e3fc72e8313249768f3e436405558923d273e54ef2a02f78fb",
		"3ac0c08a5fe6742b90d1dcf484a0bc6558cc5b9769920519916468a83876f01b"
	],
	"actor.chen_yu:0:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_south_00.png",
		"6d25519c74398a597fab6b3c3a68ab7be8306e16bf93d9e97da2017d5c9140f1",
		"0137678d963c19f1eed2ca35c3333d7f4dc29fa4ee3ad0e2e6315544af379434"
	],
	"actor.chen_yu:48:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_south_01.png",
		"b08aabda936d255f3421c3461ccca0b818811fced572ce98ed9c497634d270df",
		"8468f93ecf0f1c3082baec27f5668a768adbd12b7faee671baf1ccd5d8158997"
	],
	"actor.chen_yu:96:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_south_02.png",
		"3b5a60f39fa9003b0a9a451328d0e4cac13ebc2e09f4ed740fc2a26c71370567",
		"d5ca234807fc3df11c670f731249471b8dc030937f85cf37b8edca45fd041c42"
	],
	"actor.chen_yu:144:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_south_03.png",
		"94ca2e766d73d48f2000d78978bffb1aa52152164a3c0eb3c62e2d8cdaed0c28",
		"9b4d80b1308f4aa511b4a10a28526b0592498f47c45bfb9243c4c71c5e68a0b5"
	],
	"actor.chen_yu:192:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_west_00.png",
		"ed7712885d40d1fd4832aeb2643f858c3522a3539e694340b5fdbf8979c06075",
		"7de55915b200acafb0557efa0f40bbfef6ac7f72bd33b9ddc65be3fa89da014c"
	],
	"actor.chen_yu:240:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_west_01.png",
		"9dde4ebc66455a84e4c30bfeaf63a3fa31964b8ed1299b5b1403350df2e65ca7",
		"05f8775807435074745ef74a471e38f65eb212cdd3e22f7ee233ae13caade8e6"
	],
	"actor.chen_yu:288:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_west_02.png",
		"93630d54eb1d9f1bae63289c765470fd3c61e515f7aade2fdfc827d448852c85",
		"c21a2aae64162bf5dcf718d715f7905378099b781216ccfc59c31bea449d1045"
	],
	"actor.chen_yu:336:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_west_03.png",
		"9b323daf7dcbc781a44acc72e023a60d8ae4c335ec38c20329da416608646d02",
		"ed4a8b5fcd076654ec1c6f3ca688681f515ebc5705eeaa2a7e5c6e9088f08b1e"
	],
	"actor.chen_yu:384:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_east_00.png",
		"74f9e00b95a7ce3c000d7b6644757c0434e2fdd1e53cdceec52d98cf6bc99cb4",
		"758b467b6d9ef9feb611ad46e69e44ec504139ae53d375312add379d81d48460"
	],
	"actor.chen_yu:432:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_east_01.png",
		"32bde5ec3d8f122768351287875063698eb7d157f07034b3ff6119cc16c434fc",
		"cea966c1c18aff885e60b5d5a0f1514d980b0f00cb573a07de1e44a4c9a7e153"
	],
	"actor.chen_yu:480:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_east_02.png",
		"e112178efba507d97f55bc6b6ef404ee28979840746bf7b2c26608994f326b9f",
		"0a01f84e8ebc2a36c8ad873b4f80db96ec2c18931d7591fc779f35ae49d8742c"
	],
	"actor.chen_yu:528:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_east_03.png",
		"990f969088ce1f539457a2061066708830a25101a362e1e2ccd45659f2178272",
		"2dc22835d40f20dc529c9a6d58d0eda98cf5ebaa48ff3dcd9dd93ea831955471"
	],
	"actor.chen_yu:576:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_north_00.png",
		"ec4a797841741d9c7424d4be264c15631c7e9bfd3b7d765198d6368b29925189",
		"00e3c23f7b1af82c20ea46df49290facab17ae2554b4701bfbae00acac672ea5"
	],
	"actor.chen_yu:624:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_north_01.png",
		"22e167446753734289cf0d47da42abaa62d90677df0d755b67507ba6abfa5489",
		"4e9a71786108f3aaeade9270151803557f6f2a888c215b1470500b3ec477cb45"
	],
	"actor.chen_yu:672:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_north_02.png",
		"7b47e8bfde7e6c80dbc75ba9e27a8af8a50355fdc7b89013688e694e155ea6f9",
		"d69f1e5a3d538e21b11532be34d68119ab91f5747aba7e14da9056edb31765ef"
	],
	"actor.chen_yu:720:240:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_sweeping_arc_north_03.png",
		"94755fb6f4fb92aecfcc184cd61db4120bc58b83df49e653b503e004e28e1879",
		"fde9663992cb63fe9112b20029aaaf6931a214b1089b930a9db0fc8a44ebf263"
	],
	"actor.chen_yu:0:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_south_00.png",
		"bea82258eafec4c694e83617fdbfc71cf9c3ffa2793b16e9214cfc792ec97b25",
		"541c638546a3417bbdf45e89cd53cac10da7bbb928c138c4c485216dec19fad8"
	],
	"actor.chen_yu:48:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_south_01.png",
		"9a3b13ab533b08ac7e729b98c47c3b6dbd9ad7102b2461bebfc3c6c7898944c6",
		"6201d4473198abe7fde7af33f59b376a8dc59182171deb3fd5f45b6080915ca9"
	],
	"actor.chen_yu:96:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_south_02.png",
		"f68636a5be71f3bcfe1468e09db069e01163c463f634fce71a036d0825df6437",
		"aae19186a5db2e23689300405ee81b3ec6336a8f35a067e1abf0e8c4ebf02a4f"
	],
	"actor.chen_yu:144:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_south_03.png",
		"7d02abdf423ee0e902aba56f4c30f1c6d42d8b289a134a9e37bb4a54c006e571",
		"22b0434404e0690ad276b140ed2ff460efc1e85867368d414904402320fc75a0"
	],
	"actor.chen_yu:192:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_west_00.png",
		"23386dfc2940409bee0c46c02b57db8453b1207cd46aea834d2fb3ace932f9b6",
		"851f320a21c0c4d42d36004d850b0704c1db25fe7ae5d0ebcf0c98d67352e33e"
	],
	"actor.chen_yu:240:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_west_01.png",
		"4d6df9df4dc747da70f50123f4ff6857f5dae0af869b3202869e958315bc9863",
		"ef09b6bfcafcb9d5fc7cc7145431322c5919f58fdcb00e0c2fa20057911d90d8"
	],
	"actor.chen_yu:288:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_west_02.png",
		"cec4c298a155b8252253de64a5eda7a6f18fb42351c8c76b670944c5f0bd467a",
		"cc97ad3c84a986d72c0e037b2bbaceb6305a20184d6c8f472f0b2ba7918b4f0c"
	],
	"actor.chen_yu:336:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_west_03.png",
		"5bc43738be0c9fbafb10dc4f3368f7f2cc0dd26740c2160395b5aa0cb4a0383a",
		"23e9f68a4d602d5fe3d6f1aff8302fd027725e8cca5047f388670183eed6be06"
	],
	"actor.chen_yu:384:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_east_00.png",
		"ebd3b9ed6dc84084eca37fd0c2c464961176b2187ef10046198b2e014da8a0bc",
		"e529223bc3924a94164cbd9fc02ce502061fb5d3f5724548001599296e5f57f7"
	],
	"actor.chen_yu:432:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_east_01.png",
		"195fb7d7f962b8ba3c614cc2b0fe7c74a52c23734885c27efe5cbc37ad7c4ae7",
		"a3cdd9cffe39a241c2186cb6d523061ffa8e7e775142eaff0582b3e998bd0089"
	],
	"actor.chen_yu:480:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_east_02.png",
		"03d0ef93967ebae9b80930d9b3f413e179a71685cc158cb1b10632520905de10",
		"8ed36a03d20a9be1b9338544384d8ffd2775484f1d1b3301f23903c49ac463c9"
	],
	"actor.chen_yu:528:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_east_03.png",
		"da041104fb67c834f6e964c8e1b82bb0e84ffc419c20e98a36564b0fc2b0f77f",
		"df681191e285da7f20027a1f317188095374866c8ac5f839b82b12ec964441c7"
	],
	"actor.chen_yu:576:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_north_00.png",
		"596908e5baf138f0357ad8bfc5f94ad594803162779b8d34e9dc3fdf5850e370",
		"242f636cd9350b58ff08181ba375e42988998280cbb8007190bb7ff6cb4bae5a"
	],
	"actor.chen_yu:624:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_north_01.png",
		"63a3d4cd359c851f5207b6e8c7fbb6145ce89295267caa4b583c653a23ba4684",
		"98fe82e4dc24a9dbea49d0386f21fdec0d5bd5ead295ae567cc5cba81a62f504"
	],
	"actor.chen_yu:672:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_north_02.png",
		"5cede5b0ad73a3e54c7b277e83489efc01360c090284f5709a3d8373d08cd19d",
		"cc8150699a3dee10ed2fe34a1bfec0a7f73ab5c590d471b1ff72d63f4446829d"
	],
	"actor.chen_yu:720:288:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_palm_cold_wave_north_03.png",
		"cc6c191848af89c0260d40517b13ba8b0cd12c48f0352c47cd16ddf89e9c15d2",
		"47a3bfddba873e38164451a956f806053b60e246be4ff3f7f9454e7bc14a54f3"
	],
	"actor.chen_yu:0:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_south_00.png",
		"466b2e8975dc3a0df1e79944025795745b6b54722d90ed6100176b03f141326a",
		"bf53d0b27097793dba522b7ccf01e57a5382e35b31136e898d5c694b7e660cbf"
	],
	"actor.chen_yu:48:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_south_01.png",
		"e4a6de67aec4dba264d4c08e6bd9aa4dbba36f829f58b9c5c9b12a7fd1b3b828",
		"9d23be5cc21ad04500194d2a954202e6bdd2493a330eadbcefd2c39449c7a801"
	],
	"actor.chen_yu:96:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_south_02.png",
		"41a367dea568396747db5831fb31b31bf05c49a69881b0d05c94612686aa032b",
		"dcd8fc8fae116be30cf1c8dfe378ba4f851d3a8e690172e69d884b452804be96"
	],
	"actor.chen_yu:144:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_south_03.png",
		"cf9fcc73dcc17185f47ccaf65ae16abb75ed06f562d269d44c57f76988ec44d2",
		"cadcd3fc9ebe209d7379dcecb65ddc8b60fbde04691e769b80e20541b88b03db"
	],
	"actor.chen_yu:192:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_west_00.png",
		"0dcc40e75e701b680e69f59619e799e175d95ac55525aad47912dda1dd84dd64",
		"f052cf81ca9954b910efc4127a32ee19b364055df78d7b125e94eb57d3b16a8b"
	],
	"actor.chen_yu:240:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_west_01.png",
		"3d9ae9718029fbc99cf2c35dc7e590ad063ebb72b705ebfbe788f2e03d958e70",
		"29a2dbce9c71b754008e35daa1c79f235f3eb6a1c8cae9dbfb0db74a0c685d1e"
	],
	"actor.chen_yu:288:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_west_02.png",
		"d0eaf08b1ff855e40fc9ca98dfce82fcddd9efe9eacba9a09b3a3ad47b0935db",
		"bf51bd14878378349070349f2cce6eb82d945dd9a5ae481bd62cc838f9901187"
	],
	"actor.chen_yu:336:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_west_03.png",
		"9c9fb49915f967b1a0c002df12595de4f9d01a650e4cd9ff3a4b48eac6a50774",
		"9c5d10efdafd3d2daaa665ce38f1de8fd639f4685356cdb51f47a4875989a20a"
	],
	"actor.chen_yu:384:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_east_00.png",
		"03e81a1a69b958e4137f4300877d6232ea1596af2f1c9d660239fd01b5eebb22",
		"f36d4b387c4b1c8110b1d255072aae7d873d3511047dad04efb5650fd3d5e063"
	],
	"actor.chen_yu:432:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_east_01.png",
		"ebc43598cf2865a31866a69a183216524d8d6c85ac5a1032b9c98f5c72be7292",
		"301ba57297b18ffbb0f9604a4337078d9b115c4dd24a2515aa19526c4426c18a"
	],
	"actor.chen_yu:480:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_east_02.png",
		"d5cf7c2cfbf7d29beddc470cba2739f05c3ef7710d0ed1a7c8a5e36b6428d0b3",
		"1a402fd9c30cc5da94edf9c5e5f69bd50685776d8ef1bbb1fb3a97ba3ef9c4b8"
	],
	"actor.chen_yu:528:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_east_03.png",
		"c4e1194363ffb41e0988067d7be9e615e770aed8962548eff7d006edd8634cdc",
		"9d5b71af15edd705482fa7643cfdbb6a4b5b64512f0cb0df1febf4e2b1d94076"
	],
	"actor.chen_yu:576:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_north_00.png",
		"f406fde0cf0b2d5a7b40ecf2fd22c39e86198255d715c72cd6bf9fcbe06c4fd9",
		"0d7ead8c3aa18b3274b960c785f5103f332566b80b02209595dcc3881ffad2d6"
	],
	"actor.chen_yu:624:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_north_01.png",
		"de35833514e03505627f8ba797519b4eac77987ccc4f551c57b16c9bbf0add61",
		"2540423b23fef30688cde49143ffe3b5a6dc8b3a02991585864cc2056c9d0f53"
	],
	"actor.chen_yu:672:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_north_02.png",
		"ec2bbd1b60900088ae922bec39ddaf17d71abaf917ba2a582251ab99329f5dc7",
		"5cbac1a1a4d46d1fdb865b3a9f87aa749b21c93ad2b1d0ca18161ad6cd7d52ae"
	],
	"actor.chen_yu:720:336:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_hidden_knife_flight_north_03.png",
		"93d84b0411141537493e2298557b4d191f94f573b58c9855c65226041e1b2552",
		"c2fbc12c0b56463a158cd51efb2593ec39a92bb1759e6f0fced215c3e44bcf8f"
	],
	"actor.chen_yu:0:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_south_00.png",
		"a93ff019c9a3e9b41de2d8dddc31700192dda072403e5be4aa076f589388b857",
		"a7be4129dde1ff856cf74e39edc0ee1c556130925d7ca252811a86fbb3966dff"
	],
	"actor.chen_yu:48:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_south_01.png",
		"8e1b81d0615b504dc473bdc3ff60e477a3a4a3119e0e697a05c43089a9c1aa87",
		"4e621bcc92dbb3676baf40714a271e1a5af95e529e69869f5318bc0f361c1e46"
	],
	"actor.chen_yu:96:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_south_02.png",
		"0dadd920b9c5a55c479dfd4a7e5c5ebe3193365d7d79fa368544b8770741deed",
		"03566e10bd19d0238022c9138369c423911cebe134c5c3dc74523cd3c72b644b"
	],
	"actor.chen_yu:144:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_south_03.png",
		"89d945942383739868a88c63b52b9578c6e5451ce14d0729881feb314909d170",
		"72f5638113974c927315192786f679b231ffb2ac6e7cf1328096c4c66cfe213c"
	],
	"actor.chen_yu:192:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_west_00.png",
		"a491f0d7664726605cedb54fc807e904b6f66f80c372b182ce1d41d51b4b4100",
		"c83d3cecaeb68ffbbc18da984377b83b3726f55d28179c15a6c523d3f955e4b6"
	],
	"actor.chen_yu:240:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_west_01.png",
		"893bb95f22a570109f1e3190fc43e920eecd3d035414b92ff67ac7a665b51533",
		"bb918da3ac635d599584850d707655523d123a0ba2f56d9755c65f6922d9fdca"
	],
	"actor.chen_yu:288:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_west_02.png",
		"5c60f8933d29a299768bddb5cee2ac919eb37cf17a2c105079e1dc0b7a4d9a3c",
		"db1a4b17c71c17fdefbc3f583cb7be7242742417dbe2e962d6d5ea2af16d8d61"
	],
	"actor.chen_yu:336:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_west_03.png",
		"82d274d23093c5aba5e316bfe424fb489b3c7b89da7a0db37d07cdb4a0d0deaa",
		"1586065e3399573fed72278e90b3abbaa64afb06bd92361eefa1887fe52650be"
	],
	"actor.chen_yu:384:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_east_00.png",
		"9470e6996194b887efeeb3bff222e053d198b8e52cf440a941552d2378a1318e",
		"f0f4c74e82caf33de55a67f3985d97c312bf4c296793a7cb9a82a712d22c189e"
	],
	"actor.chen_yu:432:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_east_01.png",
		"b52dc20912e7973395321e929d8872e946b15e399b3cdd87565131f317fd7209",
		"384742b571ae9c2a3ba59adda02729a1a58891fcf6cf12b844f0eb5294501023"
	],
	"actor.chen_yu:480:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_east_02.png",
		"769871470fdde2fa57b79c3ec9bc267ef52be618fc70359d53694ad333aeddf3",
		"071896d0089435e5533fec88cd2761fa2cf066984ba60dfb29deca62d26e6dc0"
	],
	"actor.chen_yu:528:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_east_03.png",
		"a9c293bc543b1217d58522fd3ca3f928ed47e4a55e41984034890b8a42027574",
		"f45c9019cf89d17e20a35291d61bdaae1a3e19b047b3297d571d676c393fd8b7"
	],
	"actor.chen_yu:576:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_north_00.png",
		"2987464a1c45d91a5bab4b3245a900d6da3e0bbf0a1b13b2530af66f9db1f15e",
		"5fa86f26e73eeebff3dd5698383c2482b85f6534ce70c9c4fdc6739a4e87c505"
	],
	"actor.chen_yu:624:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_north_01.png",
		"12e8ba3eeace06f43ee1daadb6817544106986d8c07cfca53ee550cfe9591edc",
		"702fd82ae56700e7bbae4224ae9f25b6b6773069600b95af9251640d94f191c2"
	],
	"actor.chen_yu:672:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_north_02.png",
		"db2f50a12ce050a1284d62e29b7d8937a745af23859aa37b8837790a3416ed8c",
		"aa887c629b8cd383f2a653e4762a56c8373ad073d9a70da9809b7021f3b670a9"
	],
	"actor.chen_yu:720:384:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_wind_cleave_north_03.png",
		"648fa1f74f738931e387f7f7cd0a71f9399542c47b77844bd6856e0f5e53db14",
		"f9ab7139963e79c343dfb510af47570293fc5a93811aed94073333181f950c29"
	],
	"actor.chen_yu:0:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_south_00.png",
		"be77dc8dbe80c35da75dde25b2f3c8a49a64a2667ae67e5c2b5df9f0593834bc",
		"3eb6b5f22df277bcce0839dd14beb6753bda351b0d94be17ef3894efecfec3fd"
	],
	"actor.chen_yu:48:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_south_01.png",
		"333d69e29e4d735a97a26bc6cb08c326f539957ca90ad7d0f0608e403c617866",
		"c54cae3a8843261f3e4a022ca054cc9637961da1b0445e20a34f72ff665e72fb"
	],
	"actor.chen_yu:96:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_south_02.png",
		"36c87542e2ec8a800a1fb23db7bbe55a0e12f644ab5588bf888d85a9658e8453",
		"5de719f4cc4baf8464e5dc3d9caee77c593329db602f50ca3782db4a955cbc83"
	],
	"actor.chen_yu:144:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_south_03.png",
		"eabb7f420beadefa611d489471b36323ae2b1fdfe71b043f15373a0f94ba53d3",
		"26fb6e78d2257095e009dbc0447546126bd0056826b81347f45389a87668798f"
	],
	"actor.chen_yu:192:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_west_00.png",
		"8abdaab9235684839caf3ed42329f6f956677229f9f0b921980191c05384beda",
		"536176d7d84b2efe1c1fe31d9e00bf7f1d70b56fff2b12c63fbfb2603afe2d0e"
	],
	"actor.chen_yu:240:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_west_01.png",
		"89d900dec448e60abe2000dac946d34f7fc3d3afdf7cd6ea66fc2955f3b8dbed",
		"2884a633b12f9c734c27ca3a5c2e63166ff8f2d286f78ec889d755375acbe996"
	],
	"actor.chen_yu:288:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_west_02.png",
		"ffa0378ac2bc412702b0b293faad027a2d0d64bd3da5f4f669fe01152ad64584",
		"13f41204f6bf0830cac9c20b8b67d5aa49d2fe0d1b7129b07a4a5d22b4b9a520"
	],
	"actor.chen_yu:336:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_west_03.png",
		"387b4a37029c7042d257188331ad321f38ed4f1447ed18d939c5dd02788ab4a5",
		"fd617f3bf5d2984926c0f382706251af9020269bf7b0d61bab97948af9076e84"
	],
	"actor.chen_yu:384:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_east_00.png",
		"feb0bf6c2c64642482496ccd573c8051fe3c31531476d32f5f8baadf676bfe89",
		"c8f42a6d0ca955cd131db64f388e6eadecd7d597f0c68da225a775ab75d89b6f"
	],
	"actor.chen_yu:432:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_east_01.png",
		"51bcee810f140519469b503a464b9365acf8cec2c77b9f0bf288c4932067cdd2",
		"91313c9a87cea3f8ea690cca6b65a64afb32a6b9dd29224a9539d6b9240a68e0"
	],
	"actor.chen_yu:480:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_east_02.png",
		"dfbcf0bf7abd4b6fb1df623111166d90251479d39ccaed722b892457105f7afe",
		"70070a1fc0fd3d0ba4f4b8ccfbae3dad68ec0b4638a17ee6e2044989bbee595a"
	],
	"actor.chen_yu:528:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_east_03.png",
		"7a652c8d702cbd0f807b064eb445ea6f574477d43fc31c2b0ff736c8952d1605",
		"4486e3b7e590cfcf24ac5d192399944b3718e68609bbe59f9eb205a8933b67b2"
	],
	"actor.chen_yu:576:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_north_00.png",
		"6f049a1338cee4d2c3f990f6604acf9b072171bd8a1dcf87ab434f9cf097b5c3",
		"418bbfb7e52fd91895eaa660acd211b09db36a42d0d2ec2bcababe5e466352b5"
	],
	"actor.chen_yu:624:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_north_01.png",
		"c54273637962d339a5c77a08890c8680a570e89842921fdcaae44008e8776646",
		"29de8170108065877d3946b73b37550960ff8e6d2815de032893ac4974b082c2"
	],
	"actor.chen_yu:672:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_north_02.png",
		"19e5dd62b9311d9a83210ead21a21c2aaa8906284c10d4f3926fd87dd41c0794",
		"87fd41b5264e6826da9160ca3caface1f7b55979b5e90c2863ef0f04fa6f29ce"
	],
	"actor.chen_yu:720:432:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_pudao_chop_north_03.png",
		"7e2c213b66b82e9f18367dcd6037a603a35ad8eefbfaad4dba759d1fb99955a0",
		"37fdb0b221df48f8af59297a3486c5576a19da1df83b9e27262a702105e22eb4"
	],
	"actor.chen_yu:0:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_south_00.png",
		"80d9a663028dacb1e546d872cab85f28661add7fe66a27ffc136550686f2fcda",
		"922ec09b6ac55afe47a75602c36af890e9d5c788bbfa68927b7854caa79595d5"
	],
	"actor.chen_yu:48:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_south_01.png",
		"d6154b3863a8504117a78cbfcc7a15d83d8eaea168692bb13b4f3809f09b8546",
		"25bac226eaca9f69047b56d5bc00b0ffee7d4733a397f43a215c72175dfe5f86"
	],
	"actor.chen_yu:96:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_south_02.png",
		"95b50850b03d47f2cc80376e8c6f3d14cf088ce0be7fb7c15201347a0789bb9e",
		"286f3592e04da86d0f271fff58099efa074e935bedb08c2f66e5741b47e515ad"
	],
	"actor.chen_yu:144:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_south_03.png",
		"09442a0d7dc7fb54a1e0fa73e4491fe7408e4d05727a2a9f9223325958376896",
		"90202b83460cbf75cc866fc0eab42f919036294f416aae16794f1b665ca41ac4"
	],
	"actor.chen_yu:192:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_west_00.png",
		"b02b5e33d026b2a17677520e3b75b86658762ee785a6976e2eb724748c7301e8",
		"2291252776c390f0e9861ea13ee52e5b6c7295da2435d6323e20ca9b58686f8c"
	],
	"actor.chen_yu:240:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_west_01.png",
		"e1cd8e7b5961af98f1e15f57972159e2251db2986980859e3476ff92e56464c1",
		"f915634266bddcbc03acfb78a286878f89620a4fbe27d75b29d6aa029ff3af68"
	],
	"actor.chen_yu:288:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_west_02.png",
		"6b22dc2f5f1c672afc40ba2b53d9bac20664295e8b271cb8e6f36b37d486fdf0",
		"b9d850f35e0df16f9c147eb613a7efe93d6be230efec6da57c1b44f9ad81905c"
	],
	"actor.chen_yu:336:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_west_03.png",
		"b259dfb7287362fa8ddd79db806abeabc8371a877a2dec155a0ca446f1c2bd2c",
		"cdb1eda6600fad6af8cfba5b9f27b9c803f3ad78f4aa38a2de7b07950e544356"
	],
	"actor.chen_yu:384:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_east_00.png",
		"6cf245d35e7d28eaf4079ea0269139c4fe6a9f2efa43288ea4ef6922b8db6ea0",
		"51d1511f09f11369e7e12106756b0d9e7e6b02fdb30cb0de55a9edddec8fb78b"
	],
	"actor.chen_yu:432:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_east_01.png",
		"213ce7ea31e663431a582fea8d8e18b02a823a5bcdbcb8bcaba48c17a50da3c9",
		"b5324b2587a6d469ea7377f199fee461247e60bcbf90356e796ed70677f8fd70"
	],
	"actor.chen_yu:480:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_east_02.png",
		"060770f589fc6b9772f38bf99a0bc744212122256e0bb7c6b4bcc13dadbb4e30",
		"fec14b9af3cfbd4790dcf7bba39defee2cb04614acb08bedbcdd4f075a0ee8e9"
	],
	"actor.chen_yu:528:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_east_03.png",
		"8f1efbc175e62989aec8a85f5fcdb6270c615fa99381894636d88d2dc8ce90a9",
		"ae34ea9df7d222f3bf3c32e77dbb571e3dd77080d261f9913260ff017fd2f822"
	],
	"actor.chen_yu:576:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_north_00.png",
		"20816103607d8f59d21a21b2e78e0c62a72c1df2132978e6b02290f7abfa3a3b",
		"34799458b387d38eddb00e3335f4cde454f70feb7108ffe38977b459a32bbd9c"
	],
	"actor.chen_yu:624:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_north_01.png",
		"dec007f46db0456cc4e8014cbe1d8f839226cb6d8ec20536804b59ba2f058dcb",
		"1d01be0a69bcd69e93d96cc8ba5ad34f546cf3ed8b62bf61b2c52afa2238806d"
	],
	"actor.chen_yu:672:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_north_02.png",
		"1e85a0f22f1a403728d641090ea8d0ae413685ea7364bd508d100911db7d2af2",
		"1a144daaa2c7cfea49241a72dc5b3dab24290b51b442e3dc81872df6f81b6674"
	],
	"actor.chen_yu:720:480:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_fist_thunder_pulse_north_03.png",
		"f9c76e875bdafb9d1057fa3b5fae326044ac8c6808cad034bb6afabe23865edc",
		"28d80403a2c9ea8408e2c84e70eb980a4880ac7fef4c16a5a8e80c609da292aa"
	],
	"actor.chen_yu:0:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_south_00.png",
		"c7d7c5e346d4d644050eff67548866a83f53b20f63df5de19e60cc31469ea692",
		"d00319671a6ea54717d667ebe9ab0ec601411fa5b7987898a56bb5ed7cbafca1"
	],
	"actor.chen_yu:48:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_south_01.png",
		"de64037dbbf8f595d1c5b5d35c45351a75b596be7cfd5c08187aa2583e49531e",
		"40e7910e9cc44129f5e8487e118fe906424670ea39101e9282e8ae898eb8cbac"
	],
	"actor.chen_yu:96:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_south_02.png",
		"acec59f85f9bc4aba65b6ec6e29e5d67c15c0736a7472c7add008d6281e25d9c",
		"6ccdc7d5eb77726f8bd40bd38301e734440e4fbd3d67fc2c86cfbd0e4cbfc272"
	],
	"actor.chen_yu:144:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_south_03.png",
		"ff1fba5096ba7f9c25b0633bba1d011be67f2d92434837cede2e298d981e1efd",
		"ddd97f0edcb2a21f773e8affe72b0cc9b2d15023d3070d35ebe851402b78fa3c"
	],
	"actor.chen_yu:192:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_west_00.png",
		"1419f022dd7f103cf9964bce88209459b97eb6830b85dd630f926133fd4c4f57",
		"362301c1f122b98e0aa04f9d899f6783a56ef31b8a5f7d6ebfdcab072c7a0ab0"
	],
	"actor.chen_yu:240:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_west_01.png",
		"6076a9c056e8c844b6eee9c4053a405f539d88c67286645d9ae1defcd23a7f55",
		"0062439389a6873e9cf5829ccd1e5ee186211572e817e609fa8072ceff588b33"
	],
	"actor.chen_yu:288:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_west_02.png",
		"1747f07f83e868a04fbc811825b68e2af92654190232eeb1297083417f36b6b7",
		"695fc1d19adbfe446b7dfcb154394d23a9b4c00b3f80991562d661106b673640"
	],
	"actor.chen_yu:336:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_west_03.png",
		"c475499a7196f9b033eb9901b8f26e1ad65db4af3bb1cd72ff8b96a5b0dea60c",
		"e0bd2e885ce6f2a58809eb7bc21cc3eaa342258b2c4c53bbc37092207f8cc1c9"
	],
	"actor.chen_yu:384:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_east_00.png",
		"a86ca3bb582a1dacd673521a29bdf597a2345e4597d14313af4e84f77691286f",
		"dca6ca979fd2a4e9f455fd6a36483e4ebd2b378123a1b9503b6f8061e298e805"
	],
	"actor.chen_yu:432:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_east_01.png",
		"e6b306a1ae9a6c4561b1e1e417655a8fabead77a2698294d09cd574bcef1cfe1",
		"9df2f927d207495c17e44036f83ae96143a52391e3cfaa8ccf8dc2605f0a1d11"
	],
	"actor.chen_yu:480:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_east_02.png",
		"2accdc9318ee7a16b771566d0be8d7008a0ea0347a2d3ae72bf05809d2312fe0",
		"51946a07c660f9ab4948dfa74a8d2bee55c38499746b5e41d4a624505743c41c"
	],
	"actor.chen_yu:528:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_east_03.png",
		"e7609eaf54b8ed2d7af5319e6c5fbaee5b8d9a2955a7d59eab02fc5d660bddf8",
		"d12486f9e20bc0bfb8b96a0e6b212b122c7ff1999148d303a3b14ff560b2d074"
	],
	"actor.chen_yu:576:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_north_00.png",
		"f2c26192e7901f8eeb39f6c78d61444fe0925acd1a00de6c6d37d1b907ca6480",
		"0069c2dad3fe9edbba3fd6989e040d7bb97ad7ad26a21302aa60de7e450a51d8"
	],
	"actor.chen_yu:624:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_north_01.png",
		"c0885f59909b7327b964e987d5dfbaeb7dc206088e1c141ed784d85b1e5bb168",
		"98977cfca2fa3278bbe17ec85cd81c2551e3a64c6707b75826a4069f0dae64ca"
	],
	"actor.chen_yu:672:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_north_02.png",
		"cb0dcc2720fa96a4d77b3a20e67c5db4c147b24be9709a59694ee5a36a69e4f5",
		"98d0b6f0886dd9bb35ef898b039f4f344a0bbd4dc87d2127fd3c45c82db5923d"
	],
	"actor.chen_yu:720:528:48:48": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/body/chen_yu/skill_blade_thunder_strike_north_03.png",
		"e1a5f1c166be14704a212f5675f6e6778993de866e18f05876dd74d56d89b1d2",
		"5c2a4926d8d99d8ac542da6b37730993ff2c641d677824bba8df34950f0dbdb9"
	],
	"actor.a_he:0:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/idle_south_00.png",
		"1acc833484b7f0b848a368d6b1add03bea7152d74003929b7a3f0d3ad01a176b",
		"270c2f6a557c7b5fa87a583c38ef5c6316dd5b8686b91da8363fb2fb85a661db"
	],
	"actor.a_he:192:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/idle_west_00.png",
		"921fd96af2e067c006923f606dd4dbffff0e321392e3a5dbdedbead61f0e8d96",
		"f49e25bd3eefc4aeaa0d53eee387d01781a15825aaf682d072230f2b706b8b8f"
	],
	"actor.a_he:384:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/idle_east_00.png",
		"8c78476ef7d39269ecdc03089f46e0b5a8c56ed6437b9bf3970d7a87c85fe671",
		"c7c6ad5dc2919b714f244d5e8c2766b3e3f6c78a626e8be4a98228fdd5b11d64"
	],
	"actor.a_he:576:0:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/idle_north_00.png",
		"5afe3617d10e73539dd0365d085c4a2f02a59bbe32364dce10ef848ec617f216",
		"cf7913a129e2c93f0ba1b7b5461440431af1a7922094a683ed1003fcefda1bbc"
	],
	"actor.a_he:0:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_south_00.png",
		"6174bf88d92c6779aef1eaa9dfa3b4dd492cf1c0cb81144e2c4f754c57ff529f",
		"36c8b12b3ce61b394a4843a457c609fb9498f0465a686181d8fb657b8e9d125b"
	],
	"actor.a_he:48:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_south_01.png",
		"f06b6830b8ade3fc8e628be79e396aad4b7bac978fd962368a7aa5243e10e722",
		"ef0fc0c77d68bf803b409d266d9444c90d7e791f5f69d117a10eef3653824978"
	],
	"actor.a_he:96:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_south_02.png",
		"f4884488a9ba75b15896279543f6b20cce4eaf3edc95442d89ec272b942306db",
		"7d1adad4d8aa1dd16266288a57717abff863bf4f2cd1b76da2bf9354e6c9c0f2"
	],
	"actor.a_he:144:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_south_03.png",
		"170e71308f9bcf1aa4ef1a8dd82ccd16804b59a85d72fc73c884ea3f0f272fec",
		"f2e4fb72e1d27576dc0b7bd81e2648230d2f79df426c097d0736089f633ec2a0"
	],
	"actor.a_he:192:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_west_00.png",
		"8126a44fb846a43448bd1542c2d3c8dda39e7c1c03c81860035a1d9749cfdea0",
		"4e8ffa758f0d070a98d3c782b9ce0fb882b83d79fcedf38d5a10e11e517f9c57"
	],
	"actor.a_he:240:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_west_01.png",
		"4df5a1d7998204379e6deace79f5955a817f760121e46e12d3a521f2d2df3544",
		"4fef5b28654922244190367f12f7b8fac41293eb381ed7e202529da6e216cec7"
	],
	"actor.a_he:288:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_west_02.png",
		"5643eb9e3392db6205eae457ebc2ab897ce71db8fa4387ea6d2a21c880940191",
		"c0ed0d87d4b567ad72d140d019b6231e3b0ca619dd0221dbdb01376102054570"
	],
	"actor.a_he:336:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_west_03.png",
		"0271073ec45d57ce312e5fad6ada81706676fa4f7cdadd7448dc69bde1118afb",
		"f1563e49e1bd72d58a2f365981464488948dd6d73a11677251e1fd60221ec988"
	],
	"actor.a_he:384:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_east_00.png",
		"20ffbd0973b80047126702a61a78aca8839f5045258e4c62d60fbfb2b730f6dd",
		"7ee0823d3e0a0794e3a3933aa8a8165086c4a0bff7fed781ac9fee757772483a"
	],
	"actor.a_he:432:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_east_01.png",
		"3e82802499bc6d678d681588b2795b7cc29d587a3882e3ee2600f8aee4cc1990",
		"78585aa240dbed31e6529f68de48556bfb79a15c851dbe7e9348fbe189a7e12a"
	],
	"actor.a_he:480:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_east_02.png",
		"7f8ebdd451bfc2c69489da742a762d8aff4e451614be7348b0869b2ce51cc4ff",
		"c219b72b8b92db33aaeafdf6ca64c474c6ded01ea6c9f7b5f4b0361984934baf"
	],
	"actor.a_he:528:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_east_03.png",
		"78c7260774b99015db15ea6febc4c37b3cef2e56889aa74f12685d0fe55db080",
		"bd30694dc516b6b9b64199aa9f32a838fe4eae3385c307b4de7a0cceb0b27150"
	],
	"actor.a_he:576:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_north_00.png",
		"01aebc6cb02cebe58ee41bd4a25472f9a2ddb70e52218a4222246c174dafab3f",
		"d3ddf3257625228d2679fa7cb3917928894ce856aaf197514d9bfc5b58eaab04"
	],
	"actor.a_he:624:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_north_01.png",
		"36429227368b43e00b8f5205da6be0eeee4b9b08efdf65a3f892f4642cd54b7e",
		"23c588c61fac5d0b9713b6a0a8b9ad921345c2977729d40cb4109492e97bb8a6"
	],
	"actor.a_he:672:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_north_02.png",
		"f3126febc6992e204522b5961b2e4813ee2882df7a79567787d669d9824390ae",
		"0df29d11c751ea3aea58eb397490900364c478b7f89f674b35164ac0ca47fc40"
	],
	"actor.a_he:720:48:48:48": [
		"A56_ORIGINAL_DIRECTIONAL_SOURCE",
		"frames/a_he/walk_north_03.png",
		"f5aa28a52d61fc08e5da5739c5502c1f8d3fb1ff3925692285f3af34a63986ef",
		"62d4e9fb012e0cf47d7f84f5b6c1cf4e7b6d04908bac922e65be09d8f0ce27c6"
	],
	"actor.a_he:0:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_south_00.png",
		"b4c9fbfa8239922260c7524d3e7661e2da1a718f1725243b7ab244459b969e9f",
		"5855a3ab464f1c0019888e630628fbc891ac124bcba8200996fd56bdc44f5b74"
	],
	"actor.a_he:48:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_south_01.png",
		"8debd575f8dba00f53e736c64c3d81680e7a16da340223073001a8c00eebac5b",
		"f7ed6e781d593988bba9ec802465ff830b6a2723b5fda468dea86d46de1a94d6"
	],
	"actor.a_he:96:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_south_02.png",
		"0ca7167fb01341289b5346a3c99236aa4b00712f2e8713f74fd077db3bae2b7d",
		"4d7543a972bee208a2c582665b0f8c9193b2ab297da914fe07c8c9348635d7d3"
	],
	"actor.a_he:144:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_south_03.png",
		"06488c9c38e2053aaf36032721c92888f0c0cca369cd24eaa74d9b02fb238db5",
		"c9e541149ce5a906e8e025272a95c8c76f9cd6ea96af5b7fb3de3c485d7df238"
	],
	"actor.a_he:192:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_west_00.png",
		"b193ac5cdfb4eb368f1ae025ab4fb2eb5ba00b0e15b729de4589cd202088237d",
		"c9454ba967155a02f3e8776072e0cd0839c0130d45721a829cb4dd186d039d13"
	],
	"actor.a_he:240:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_west_01.png",
		"8dbe430e2fa022780a5d9162ee0eb7ab59cee9baa6583356ff94acf9aa216328",
		"80cff90269edc9d2bb20de0df97e909390f7b0f74ba3679e1325d283f2acc526"
	],
	"actor.a_he:288:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_west_02.png",
		"63e54869bc1ce1e4abc3968755e39aaeddeeb005d2347009086e092e57a5d9fe",
		"336d71c38cb40318564a1c6cfa52df67e20d55a3fc16ef47ef7abb4324f309ed"
	],
	"actor.a_he:336:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_west_03.png",
		"bef26983417b6d80e04c4fe6fda206920d6e2c90be44053b5b092ec6ccafdecd",
		"51789d0d45fb03bab2e2ca7622ffcd11cc72e52b0a3cc7943e6ac8daa055d430"
	],
	"actor.a_he:384:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_east_00.png",
		"e9bf6b58902af8b9157e7f4eba0c79e3ca69039f2bf5739921722c3a0b17ff7d",
		"4a92ffaf7f9420b901d05aaf6ef49b3d9fa3488d2da9c6fdc30c30792bcf3ec0"
	],
	"actor.a_he:432:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_east_01.png",
		"3656323b96a5deda0c871c6de8e924337f0ea56893a6f83dc2f274d525a7c171",
		"91941773f866df3d798f83c473c32018f530fd2bb9878c48f1cc5e332bb23600"
	],
	"actor.a_he:480:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_east_02.png",
		"b4ea35530a765aecee582647b4cebb22af405584af2b673fbfe67d3212090c4c",
		"606abe3d86d7256fdcba2514796a877d6a0abb537abfa60effb50884d17decb9"
	],
	"actor.a_he:528:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_east_03.png",
		"1dba4871c9660b1a4133e994a5fc9e9310eb35c2e02cbcfe98d5a51bbaefcf65",
		"0b6f5ec887822de272efc6879f94df76422f4fb3ec6a08ea5c3bb1bfc5ede930"
	],
	"actor.a_he:576:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_north_00.png",
		"5e9c75b5853ac727f19f9f3f5cf61f5ac066ffefd15478de1ad059ff6dee7cd7",
		"2ab76c7d2eeed0d42c91a5d20c1c35284c2eb858f295a7aef4381ae459f6c445"
	],
	"actor.a_he:624:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_north_01.png",
		"d6043acfffcb5dc1eaeac012494ea6d63970ac27742b3cded35c3733b297414d",
		"6d75cce81bb0bce0da1c3d3082384173da06ec30452b3248cb22151b2af154c3"
	],
	"actor.a_he:672:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_north_02.png",
		"149bafd42a3b7866bb3b13ac744504d8a507bc05e74215944b376956dc520a25",
		"bf32239c8ba767de623c2be6ee99eb0e850fa6537c9ded841a2a603fae716a0c"
	],
	"actor.a_he:720:96:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/basic_attack_north_03.png",
		"0d5eaf58876e2a183790deb257ff7241b11489c3abebdc58f3392a88ba02285a",
		"12c978b1e6eada49c48e741b0b12906f01454cc84916f6cfc8e0d4b2ed44431c"
	],
	"actor.a_he:0:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_south_00.png",
		"7654c51a56cffde7360b77c51330ae2e4b45bd5ab53d51fcba5ceea50dd854b7",
		"64a98cbe715f95073c384d2359288faae5681606ec69ccf84260e9293d81cc30"
	],
	"actor.a_he:48:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_south_01.png",
		"ee60e31661111394cf81327496a4c17a0c85254fc7d5056f0645a4de9297e8f3",
		"e570b35c27832909dcaf9f270f9bf9ea43cced80a88937c3d64a00b7032deb6a"
	],
	"actor.a_he:96:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_south_02.png",
		"7654c51a56cffde7360b77c51330ae2e4b45bd5ab53d51fcba5ceea50dd854b7",
		"64a98cbe715f95073c384d2359288faae5681606ec69ccf84260e9293d81cc30"
	],
	"actor.a_he:144:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_south_03.png",
		"3acf78c8694a8da4353b8aa9f31f9bff9b2b4228e79a4b30087b7bbc80b44e1e",
		"abcce76825e105ed9c04a4fab82cc25d2110fec3d7ca4f95866e061cd4579e9c"
	],
	"actor.a_he:192:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_west_00.png",
		"700005acca1cf4460e9306c1bc78d084696e1e694be5e38b159d172ea77557fb",
		"62e70fd79746e55d00622b07b61102501b89fbb5d47115639d2696ba34803cb0"
	],
	"actor.a_he:240:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_west_01.png",
		"4f574d65272e4a5662ddd771851e811c686268f66df1945b4adf8793918129ae",
		"a8037664b974cfb8fb3c645cca7ae0687e0ec90fe10ea115bf4279150545c1d0"
	],
	"actor.a_he:288:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_west_02.png",
		"700005acca1cf4460e9306c1bc78d084696e1e694be5e38b159d172ea77557fb",
		"62e70fd79746e55d00622b07b61102501b89fbb5d47115639d2696ba34803cb0"
	],
	"actor.a_he:336:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_west_03.png",
		"e270dcc364917294d227eee34811cb116c4119e8467566370dc46a53036566c2",
		"498fe070524ed5a6f4658a93362dee660a7de3db866078e5d94d5276b15bb0db"
	],
	"actor.a_he:384:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_east_00.png",
		"e2337f397e2df8701152de53f03b9c5bc04e18408c86b7df7d2c29ede3b60c19",
		"179377854e56473cdeaa56e7759315d91d30d6d77b6f4483dc53525e6d0dd7a0"
	],
	"actor.a_he:432:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_east_01.png",
		"d1d6e1cd506adc2b0d700109d861aa035b4f1df7e1d0c034441c51cf1c3ba2a3",
		"a9deda2f623fb58612424354fe1846130618b46e396624733a48a0381a0a413d"
	],
	"actor.a_he:480:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_east_02.png",
		"e2337f397e2df8701152de53f03b9c5bc04e18408c86b7df7d2c29ede3b60c19",
		"179377854e56473cdeaa56e7759315d91d30d6d77b6f4483dc53525e6d0dd7a0"
	],
	"actor.a_he:528:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_east_03.png",
		"3927b9fc6bd2377e66186ef5b8b917f79a6c259e48d52215126188786a6f2435",
		"3d5fe5d501b22b32d0c413ff176c6c2929a6478ea92c9b47b611bccd1b06eda7"
	],
	"actor.a_he:576:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_north_00.png",
		"837836bf8dc432579af70b506948491db39093f849b354b13b3201334ad39f97",
		"4db9fbf4c42d34e88c2a2c9fdc64afe447df68573356ad93499ce57f4705559e"
	],
	"actor.a_he:624:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_north_01.png",
		"3e0e865b156af3bf332afe51f9db2ad17f545e2c7db3a54ff067620848cd70b6",
		"4c4119a0caab6d2e525fdcd4092a5f510d281277dda4fe705dd16fa784c76e7e"
	],
	"actor.a_he:672:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_north_02.png",
		"837836bf8dc432579af70b506948491db39093f849b354b13b3201334ad39f97",
		"4db9fbf4c42d34e88c2a2c9fdc64afe447df68573356ad93499ce57f4705559e"
	],
	"actor.a_he:720:144:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/hit_north_03.png",
		"7127568ad7bcc86f7956a264db65cb13dd3aa0402492b4cfb187fa77e10a891d",
		"64a19f2da3b3cab8e628f94dc206b5c4245b6b2916e727d5cf7f20746e7f3a29"
	],
	"actor.a_he:0:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_south_00.png",
		"35daf067dcba9292663df7bdf6ffae223feb7f80e16ca9f9fbe3b20bb2324622",
		"b90ece1cb10a255c55c03c6b19dfbac6739f30ca772f73c4e91644d0be6b8d70"
	],
	"actor.a_he:48:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_south_01.png",
		"7f920152304fed21bbce3adac45157c7be8b10f587ceb755d8f8c9bd589394f9",
		"27a86a0e16826bf63b59c01b0a2e4861f85a0b3972bff90ba1bbb8a8e67bb0a1"
	],
	"actor.a_he:96:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_south_02.png",
		"ea28458ef72b5a5f868d2234d5e0879d16eddacfa722606730f8a8c12e2c2f1c",
		"d0e6b9290e0f4dc9c3eca70108435f65685882bde60a34100bad836e6b748279"
	],
	"actor.a_he:144:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_south_03.png",
		"d754437f62d68f0f7084997521551338b29549c8f64e91b999a767ebfe247c21",
		"3b707b944f1644b6ad1aed1e3d24082b6488f7b229779ae8bec994051133185b"
	],
	"actor.a_he:192:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_west_00.png",
		"ca27c948b00f8b441e3fde9fee0458cd7619766c8d05f60cc564a2e3d93dc8c1",
		"41ccb5f6d11b3276e70d49e7c53c4c6241255aecfea9ffc886dd4fd2a6326f09"
	],
	"actor.a_he:240:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_west_01.png",
		"9e7c107800bde1042099fb10e0870e311ea2479de435e3cccefc68ef3ef60e48",
		"a61a0c18ae618b4e871246c6162f453df17ed53049b6a1fd2ddc40633f81b505"
	],
	"actor.a_he:288:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_west_02.png",
		"ffc405cdec8ebbc7818dec11c8063390f99330463f235bd7d0f748a387a8a99c",
		"61cf33203fc9b4ddfeb9119650a3625783fea475cca9767f91275dcbea4dfd1a"
	],
	"actor.a_he:336:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_west_03.png",
		"dbab25e46e12baa36650178cfae66c052ea090adcefc6cf6108429ed2f67eea1",
		"9fb49743ec7ae3c2d23f88606372efe87243d29d4f292d0bd246d801b730b143"
	],
	"actor.a_he:384:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_east_00.png",
		"abd14d7c2fd55fd2556f7541cc1dda6363186d95ba9c6c98946f544b96555d63",
		"46f51cab050e044d5c1c17ef84a54793efb260b527162afcae3d50130059bd2c"
	],
	"actor.a_he:432:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_east_01.png",
		"b987d73e36044570f5f69e3e9902fb909ac7069a98bab3a25924770a05621e86",
		"da441555bb96b04826c28e220df57185a1676be7df8460bbfdf85a561fa16a9c"
	],
	"actor.a_he:480:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_east_02.png",
		"65f0997b629cf90ea67507ed5feefab8e09c30253dd47f0036ed54c112c99e89",
		"2be91d379f57c8e96ad728fb4abe379bda367853f677960cedc56544e1553078"
	],
	"actor.a_he:528:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_east_03.png",
		"b20ad4d3ab15b82d4fd99a8b849ea627fd75e208893bc0a952d5f2ccc3f12f30",
		"de07eaedb54046d4de810a9f52bf5441a6760d867ffd89e71705097c6a6d82a8"
	],
	"actor.a_he:576:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_north_00.png",
		"3cdc652549679f4464ee2c7d04f582e6e91c612607470365d75e5cf3b1c53edc",
		"f49aeb427033adb8ddec4394f0226c37b905092ce341e1ddf14d957b81162de2"
	],
	"actor.a_he:624:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_north_01.png",
		"f142b71571f913192593a25cb998acdc1810822d1d1b1ea017418d905a74c8f1",
		"67cd33b4836329e0862ca1aec006b8993cf91a70984cd27a367abd8736a45493"
	],
	"actor.a_he:672:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_north_02.png",
		"7c559826d8e6e8480647d1cc065bbe57582cb4c9e840b9542b3eaaece1aabaaf",
		"1988090a288a9ad8eab1bc3f43e2471ecb8ae5fe28e46ba338ca527ce594c441"
	],
	"actor.a_he:720:192:48:48": [
		"A57_R1_ORIGINAL_BASIC_ACTION_SOURCE",
		"frames/a_he/down_north_03.png",
		"6717af2a9d1c209a10a0d5c3e03cde392bbc27d929eaa430b06e070bcad7afab",
		"ffe0c023642258de2fe037d595d2eafaef523f1952ae9b6222ee9a510ca35049"
	],
	"actor.shen_shuoshu:0:0:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/idle_south_00.png",
		"6f3402c37e88b4aa16f7afff2491236c561da39e1db6560afc3a17b1c026f1fc",
		"c3528bd12dc0daa04275cc49ff38f752c95cda52cf5a4476670828709e43519f"
	],
	"actor.shen_shuoshu:192:0:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/idle_west_00.png",
		"a589b8f6449f784b779b3c05ed17584ae0a51d29222eac6603bd331da49ea580",
		"6ae75a51ff80a5e08ab51885f3d0accf1d3ac96df550bb5137fd4fd567f2de86"
	],
	"actor.shen_shuoshu:384:0:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/idle_east_00.png",
		"50c5063db2edcf737d2a1dabec8ef3b1007ccf5ca06c7e35b7b653e7f0069693",
		"8cdb89399f7feb4a4de383b5296a0704e9471e0f8ed361688cc918f2f1235dfc"
	],
	"actor.shen_shuoshu:576:0:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/idle_north_00.png",
		"fc34e30fd5f8e96560727207e8f570851f5c349855dedb61754e4f3567767ee0",
		"5110f9d28c161b6cc9c73cad3fb4ff6e7bcc8beb932123c5b44722279e96af7b"
	],
	"actor.shen_shuoshu:0:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_south_00.png",
		"16d6d14acf9029b98e5f557ef70269047163d41a61312f159fca256034ab850b",
		"47b4e327780d6e6eb079589d0f30f21440c5f0af20d335d3e26360b04adf8ca6"
	],
	"actor.shen_shuoshu:48:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_south_01.png",
		"26589459f6cc65c03fd866dfd4cd7ab65d7e8aebbad0d6afae7385e844c058b5",
		"10ba2ab0a8f0d8ab8954904e743752f7ed2c0985f37a81393c8879d7f30937d9"
	],
	"actor.shen_shuoshu:96:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_south_02.png",
		"3cf09ec07f0d61c68d842c87792aeb6126e0a744fbf00b73d5d3ceabc8dc4c09",
		"9ba5300e74b64fa5799b8d380e0fc9ac9e53b03c590f22b5d3befee41ccbdf5c"
	],
	"actor.shen_shuoshu:144:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_south_03.png",
		"fed2812a8617b4c46cbea52e196846c376d2535a20a036ee38aab10f8c32d146",
		"c7aaca1008255fd00ee40e805a05dc28e0f254c5e4d62fe8a56aeab88793e8cb"
	],
	"actor.shen_shuoshu:192:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_west_00.png",
		"a885949c20ff07f73367d8e6f3685d5e6ae6014d1dfb7e42aa48fee3c72d77e3",
		"5d9d07abaeeb556037774fb824ac92d90aaed49fff2c100b0b859a31d1b519ff"
	],
	"actor.shen_shuoshu:240:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_west_01.png",
		"91ef7017ad2a455392fa8ef06c827dc2b0a6c2f9027f706f8d31b1ab16ed5525",
		"59f8a9efb08f5a5b02a53fb5957d3b414edfb17bf2c3c24e20f936202f72f7e6"
	],
	"actor.shen_shuoshu:288:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_west_02.png",
		"479212b8106251ad3d2ed3eb5857671a268ae39236c0b5ae3d75660b89ecb767",
		"f47464e786a42bafa594979b03fae13c122fbc8369baae1ad3c470dfd53a6db4"
	],
	"actor.shen_shuoshu:336:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_west_03.png",
		"bb61f43dd7ce35acb38805912d34fb104cc62fcffaafecb567672563de2be16d",
		"9d14b2d0a1def50f289868eb23db21589cd0e700e8ba790a3210e0cb8319471b"
	],
	"actor.shen_shuoshu:384:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_east_00.png",
		"705ecb801e0688dcb330b798713802efbd37a0a351d6910cc1ee85edb33cae5c",
		"822fc0c01f730607c82395af06f1c0872cae2a0ab3ba13204b66cdf41e3eab86"
	],
	"actor.shen_shuoshu:432:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_east_01.png",
		"cc58caa123e816dbe948015bd33e7aa0ad072e5e4898027508fc39153d181c45",
		"ecfd84ae7e0d24b0180584224146aab1c9ff475bb0be8e5f683a65b3faee4bd5"
	],
	"actor.shen_shuoshu:480:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_east_02.png",
		"178094540e42a27d394f604ec77d4a9e83181eb2c1536fda5b03757035b44842",
		"82e06123f542c864734feb848cdbe7ec42fd144f09030d2e007d20da57c76482"
	],
	"actor.shen_shuoshu:528:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_east_03.png",
		"66c7e9526c543eda6786e56773963ac8dc9e711f56b7942fba5d35fb125d6cf2",
		"d579c1e0e221c18c232f73d65c509e270c176c599660861b1122b0c824aff5ee"
	],
	"actor.shen_shuoshu:576:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_north_00.png",
		"2d16a60e5928efa70ee159dbb8409226cf14b0ab77c3731e2030935c0c9ac05a",
		"5619962055305326157d7b0e04205d35960ecb76a0b4df9a3916b67128c0e640"
	],
	"actor.shen_shuoshu:624:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_north_01.png",
		"8fb4d6d9918954db641e371675deee1e53037386c352c9a50588977cd1524172",
		"134a43dbeb3c2e27957062824aed8d0916167ed240bccdad2677e040a8a1c105"
	],
	"actor.shen_shuoshu:672:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_north_02.png",
		"ef74a6da0b1d962cfd062e8551acc037cf5cc30a83788aacecf487623ab2f07a",
		"128f456ab24d33e23e76ca08c57962c3c713725de9c060fbc25773299d0cf929"
	],
	"actor.shen_shuoshu:720:48:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/walk_north_03.png",
		"e7f67b602d0090a02c68e6a37b2e2d8af30741e98d13ec4ef92bb983a9a2db8a",
		"68c8d5791d10ffdc0d7c9e290dd041b20153570c2acddde8ba9e49b5e972159f"
	],
	"actor.shen_shuoshu:0:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_south_00.png",
		"cf571723df5804f7933b6011ac1f5ff14a25f44414b317c65a11f538986df149",
		"0679a5e13b4e174a2f6dc8ca3a4fd4ea1b9df23283c957b13a081d1d42d7dae6"
	],
	"actor.shen_shuoshu:48:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_south_01.png",
		"3becafbc109200048556794b284f73665f34bad6b8029000d7658b43114c848a",
		"d681a5fb7888a9766b8943c6ebe23986a02f77dc6eacd2573ab79399f3cbf4bc"
	],
	"actor.shen_shuoshu:96:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_south_02.png",
		"f6b4475ceb10d9530f38e10b274ae1a755f2747c89adf87f35e9490ecfc3287f",
		"91f942842a915d65e6a3abc6111dc020fa31a2625eaeef7576a7fe781c6be646"
	],
	"actor.shen_shuoshu:144:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_south_03.png",
		"a4f53a08600daf9cee47b65315643bd0d955208ccd5005e563eeeeaa2e844353",
		"6dddcad5b5c3b78d37ec9468a0e3cbb82f671edbacf7a139581babe38adf4900"
	],
	"actor.shen_shuoshu:192:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_west_00.png",
		"c41b30f3ebde86aa88385dc02c1af0a5c4de1364c859fac699f08a796b1d9f7a",
		"4675ec5b06da1161206835200e4e2c96a60447affdc5027cb2cca12688f0116c"
	],
	"actor.shen_shuoshu:240:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_west_01.png",
		"af64df713d9b5ba09d9bbd8f8fa08ffb0330f5f5c541f00a825b5ef2fc769e46",
		"5bfec692c8797a4d80e5f6f6384daf078a1c7ec8556bd7f0b07e4554936e4613"
	],
	"actor.shen_shuoshu:288:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_west_02.png",
		"36c8685f5cb6556016bd07cbca75029d965730d322e33204390c200d3b99d040",
		"bc9b356748c05ccad90b310e87cbd7dac192e3a1f856531c23279c0c9e98b57e"
	],
	"actor.shen_shuoshu:336:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_west_03.png",
		"249b7cc588f34ad6f2b13722d706603b9e638425a1216cb3036f9c2fc1b6f02b",
		"1015f140a0ce1f2e8826aa5e88cc0404c2183dd62f377bf9fd1d05b4870cabdd"
	],
	"actor.shen_shuoshu:384:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_east_00.png",
		"106fd9d5ba3a45edb5daf6794a977707a1daecef020922cf6c78c03ab27cdcc3",
		"e0a042f622d92936b0cf4e0061445475c2eb27d13d7f55eac8ba3f10e5995fea"
	],
	"actor.shen_shuoshu:432:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_east_01.png",
		"ed11b0fa3de68bd3eeda5222de5f0350208b98af25e64155a994329e900af1c7",
		"62a1e93022fb36962a917f9468a5c8d1d66d17257ee3748c745b597c9acca0e3"
	],
	"actor.shen_shuoshu:480:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_east_02.png",
		"3ec836b82f984d123a5b311bee110130b0833bebf906a20f62a88f380e035058",
		"e2cac92fcdd821a819bb849bc0628660c337907e61f3488fbca1350347759ed6"
	],
	"actor.shen_shuoshu:528:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_east_03.png",
		"b1f9c48146f5c78e58b707c14d537b32721405419af151fe1f93c0d1284fa594",
		"b55ee6f18bb177842253123f6583aeac9a069cfd676f1749055111cdf5de71f3"
	],
	"actor.shen_shuoshu:576:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_north_00.png",
		"0e07754e4b53efb5e76649a623331fe6ba6fda278b2af19e90c5c53157724ee3",
		"79a9bb4cbe9ca626e683d4ed1be50065d86c2bc7f979c7523b0298aeff2fcde1"
	],
	"actor.shen_shuoshu:624:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_north_01.png",
		"24b7aaea9fbf890c887325fa36790ca0fdd87cf65b2e73565d798996837932bc",
		"337d066060c30722f608dea1df0cfe536a80e8447dd6af6638371bfde701de1e"
	],
	"actor.shen_shuoshu:672:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_north_02.png",
		"df7b34a667ccf0c4d979735df1cf20c4cd82a7a426dff514332f18b7e6af95fc",
		"e0e51f024c42488498c317caf39e922caee25f46f644c1cb89087797b47643b6"
	],
	"actor.shen_shuoshu:720:96:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/basic_attack_north_03.png",
		"c76a2e11e041ea6bb8cef5e7a58146797cf40ce61802eed27e0a9dae1d78a512",
		"a87c2b099b1eed06a02fd914789ea3b06fe96f0417566579bc04b2a8c89a0b4f"
	],
	"actor.shen_shuoshu:0:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_south_00.png",
		"40f2d54aed1d5fd46a4f3f9f8b250e1e1ab615991f3e4f9f987c597a22b9de3c",
		"4bc5a11508353135ccadc9676d44e1ecc169ae702adc9a48a9b0731a1a9ea3d1"
	],
	"actor.shen_shuoshu:48:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_south_01.png",
		"9c711e23efd7e06fd316e40775bfdc3f6372d9f5d0155abd5c8bdaf8b677b9ba",
		"54ff77d5be5207f15c4a05928d2e77567c9de13e7391c7123382803165446341"
	],
	"actor.shen_shuoshu:96:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_south_02.png",
		"b6111c4028651f3547fe700dc365d6b2e175d334110579a1bb8a2dfd6e8ba321",
		"1eda4623c3bb2d84397f07c8ee00cac19e6adf9b0e2c9366c36a50c0676c3090"
	],
	"actor.shen_shuoshu:144:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_south_03.png",
		"10e6007771d540844c0f0df8a21c2a5bab1a4e0b57a77a96242d10c5a5ea06c7",
		"72ba0c8d1e1a09436d99210d8b8ad5b55c29766a710f3e4b059d51c490265a34"
	],
	"actor.shen_shuoshu:192:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_west_00.png",
		"3a1f2e1f02d7d400ef842f97ad283899cd9b7e31aad827f0c33c9fe1b6582799",
		"71a2e6dddb058763dc6c132d2d94732e777f7a5e4b60a6d274cf39c29c111822"
	],
	"actor.shen_shuoshu:240:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_west_01.png",
		"92318267ee0b5782cc243c07735e691a88b8e5b14d0bf7572e1f15a189abe96a",
		"a75d02c478ea3a689a0e2de0b15a0c05fef333006ae453a163356463251f97ce"
	],
	"actor.shen_shuoshu:288:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_west_02.png",
		"5f18b41f6d6ca11072175a830073522726a40629bf2f0fe4f3ae59c902306183",
		"ba044f6663698b797dc8f4b3f87a5829ca492902b33852b719fef0e364b3de0b"
	],
	"actor.shen_shuoshu:336:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_west_03.png",
		"f2801b48fdb8631b3f4b4c72fb10e3665aee32a13e1e3bde7b320f20e3275ba9",
		"1c7215a595f95fccdf9122ceb5a1478cab33bb7bfa356452f8c58d2a148c8dbb"
	],
	"actor.shen_shuoshu:384:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_east_00.png",
		"d4ce539f8dc2951fa3116d3bfbece7c6f91837c1dc846bf47c2358a4a9145ac5",
		"5241e4357d90c4dda7011fbf6728483da96bc9c6908736f697ffb4d11a0516fe"
	],
	"actor.shen_shuoshu:432:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_east_01.png",
		"62e5c0e23d2caea629869dfdbd4eeccaf5a61838fd15aaec0c216f51abf5ce4f",
		"f339d1c06ce4150648b4fe323ffc150d213235b53b3555d87a1d96fedc818b5a"
	],
	"actor.shen_shuoshu:480:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_east_02.png",
		"0aada73731e907413b6cbfbe3c5ad902c688cb65abb332a1a9c80c6c6215a6e5",
		"e7f9f7bc377f3f997b75d9fd4589b99d66a266ea43fe819095ad6245d3fbfa24"
	],
	"actor.shen_shuoshu:528:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_east_03.png",
		"adebe0aee711c77a63044d65751cdab76b5a5c5eaa47e1aca31284f8219dd855",
		"3030073920ee4df8eb477bdde6e85670c2d80097c7f2997ecaf128e85f896e22"
	],
	"actor.shen_shuoshu:576:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_north_00.png",
		"b69c27dea0399ffba58ae65a239a50adaf5f90585c65ee74ad4f16eee958b4e0",
		"26ebe80070865112ad70c646ff78c9741bfe683f7b144af40b8cb0a57a5eced5"
	],
	"actor.shen_shuoshu:624:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_north_01.png",
		"1a1b869ce568bafa09da4419230088a4524fec15efb03a73bb4cb49de6929eee",
		"e2ab4be6a8850402dc38c33fc42fc10b155e6a6bfbe9a4e9eb61976885be144e"
	],
	"actor.shen_shuoshu:672:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_north_02.png",
		"e9f8858e86a0c843ffee6e0129ce5937c80335284bd9c5dad1980ffbd4c99a96",
		"9448715a50d1a784762a8ef89c747e0476dae30f3fa9fe2b14298b5d57e623f1"
	],
	"actor.shen_shuoshu:720:144:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/hit_north_03.png",
		"99907801b8197979f0707d2881fd172077cab3dffb8fba58af0682ae724270e8",
		"6d7a9bedf4cfb2449138cbb742ecead40fc53244ccd9b5cdf3ceb05c02f192ca"
	],
	"actor.shen_shuoshu:0:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_south_00.png",
		"ec50f7d401c1d563d46f447fc1f8a6778d46aa5f7f2a75a9d3d8d93ca6bf8f51",
		"e677507aabd2c22142d6c9bd897ecdf88e756fe8771857be9432a1e6bc154f2e"
	],
	"actor.shen_shuoshu:48:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_south_01.png",
		"01f5ecdbff2e3a5d17712bde42385f7912f480986f9c4f6bd83a809211d55d1f",
		"a34907241d5e2c979e263a9c0ab1640d56795b77cfba3a9b84446040c7c152f0"
	],
	"actor.shen_shuoshu:96:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_south_02.png",
		"d5a915420beb093adf162113d1c127cffb788706eaeebcb14900b834eed70a32",
		"8b91956d2b088a43e2ec5995429cd8bd563d7bad103861200c9ba48e93cd411f"
	],
	"actor.shen_shuoshu:144:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_south_03.png",
		"dc85be2c6b099c9e46496f63f17bec0bae825ba8290e16b0fcbe9af026a2056f",
		"353d9b93b6f3779fa8bba80164f9059415f71eeb3a9570e9601e5edccc49fe26"
	],
	"actor.shen_shuoshu:192:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_west_00.png",
		"50b64aa3b8857090affc76eaac7209a5a5cc375e128ce3e40c031f689565045b",
		"ad5b09fe921716fc3443bc156ff6d168aaa270b773dcf4d79d9db26d1c7f237c"
	],
	"actor.shen_shuoshu:240:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_west_01.png",
		"f502a6cb669f479fe8e6fefc3f62f472480f7ab6dae92aafdb5685d26a18f1c1",
		"59acc290f72a160252e23ceb8a0b367678c5512148bb78ca5b5a01064b69b53f"
	],
	"actor.shen_shuoshu:288:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_west_02.png",
		"9a8ccf2a1966ef5080be6e9c113a7c4b9cd0fd82a463eda3ece801431be02ac5",
		"054b8d8dbdcb207c35336290ed1364ecf8a195cab493d53e5f953fc4faf225f7"
	],
	"actor.shen_shuoshu:336:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_west_03.png",
		"d8ccf1ade9596feed08129304b81e979e781b9b4bbdcf29bda010e1d06069b90",
		"0724a607f2bd21287b615760aac6efcb2d91e2f5c8a661a816043d5f83b450e0"
	],
	"actor.shen_shuoshu:384:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_east_00.png",
		"c65cd3c3b804b489e6012b4dd42136e73f6abaa006d1613d3fc6146282d9aa2f",
		"04009de73b7f6e80f05785b4aed0f1c6f2ed30b24cc79900a681259cddf28414"
	],
	"actor.shen_shuoshu:432:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_east_01.png",
		"12a1e507d21547c16124575cddd6cb66095dab3153afa754de03029a868774c6",
		"6e34822c110bd9fa8ec8cacf4b99f5cdf0b58bf90390027a8406cd3d51f27971"
	],
	"actor.shen_shuoshu:480:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_east_02.png",
		"f52138be4100c6eaa5fa686493ee8a68dd6c09c45534977e81ddec11f41ad67c",
		"bab0f6c3624125d32148e7352784a0fcff38445ce2b88de326ce9d16136c0e2c"
	],
	"actor.shen_shuoshu:528:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_east_03.png",
		"138ae584d2bd6aa61db148110ed84383a327ddcf1f738290039472d2713f7646",
		"b98674d13c56c519760f13165a56a652a932a97397c78d6132d1c527aa85c78d"
	],
	"actor.shen_shuoshu:576:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_north_00.png",
		"da9a06ff81bc9cc42548be976a59001a2170d53209dfdb5883f696ae9bf0a168",
		"75347369d438a5a0f727ead6cad10204d2f199f09e1877e4cf334735b21961a5"
	],
	"actor.shen_shuoshu:624:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_north_01.png",
		"08567ebbabcb4e158020eeb7603735eb36b519882b755effa8e637dc236957f0",
		"e621c920e5a501d4fa53c1874aedeb7c1c82c5672cf4d32a2b6da2f313dbc531"
	],
	"actor.shen_shuoshu:672:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_north_02.png",
		"82124d88d73c0495bf463497e88f50c22fa84585ec036986333fcbb32565d7dc",
		"6561fd60ca545748c16b09c7ea8b3284adfcebc7961b8db74c61b777d667f003"
	],
	"actor.shen_shuoshu:720:192:48:48": [
		"A58_ORIGINAL_SHEN_BODY_SOURCE",
		"frames/shen_shuoshu/down_north_03.png",
		"73fc23b501543aeaa80f21838c5a45f88f64341e39f32cab1cdcc72edaae5b89",
		"e2a189ad00ce74911e8d157e7a80f4352450d30d125a877b4cdfa62270d8f440"
	],
	"fx.skill_cues:0:0:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_fist_sweeping_arc_00.png",
		"4042fb26211cb3581148e13138f80c6f7bc6563091094981978e37d731d259cd",
		"04b73e12b49d27c5b3c4d3a838d0dd9796914452b93cbed8bf9a9758c57315b9"
	],
	"fx.skill_cues:64:0:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_fist_sweeping_arc_01.png",
		"73b3e3adeb97c37733fda619f796a517ac7d22cde84aa4e8be05a4d70a8917cb",
		"c2581e32538726706e1d2f7b4267e22b01ff74f9fccdd938db61994b94006b5d"
	],
	"fx.skill_cues:128:0:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_fist_sweeping_arc_02.png",
		"71577d58188835981a59d32cf5984101df4f97ed096e7de6d4e72429d198e91b",
		"137a544eec97cc950317390fa3b77ae28193490f5bda6c7d8f206bd958f21cd5"
	],
	"fx.skill_cues:192:0:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_fist_sweeping_arc_03.png",
		"d35a5b0491eb27384e6ea122c592a4a89b5729aa95f10fa264c447470f62af82",
		"6debc9c4e65e06ff36ccd68c2feef2de06b6a65034c514862219a2d9ba4aa256"
	],
	"fx.skill_cues:0:64:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_palm_cold_wave_00.png",
		"d9312cfcff73813e0ef853d4b6aa4b828bb267d279aed4b333fb8c643e98bb43",
		"43cd56b990bbee8d6f78375cb894013a4c4d519f9a9dafee323cadfdc2acc60e"
	],
	"fx.skill_cues:64:64:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_palm_cold_wave_01.png",
		"ba193d97fb9d3fff0774deaf82fe301eb85daaf1c4dfbd1bc5d6f4b3959bbcfc",
		"b4272b231261ca2630b1f50e620c37b8f005df765acf8eff6c4f808973a6b9f9"
	],
	"fx.skill_cues:128:64:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_palm_cold_wave_02.png",
		"587f64aad852448ed7b6cb2e18b9ed2cb475ae8cd63597f88374af90db26f2ce",
		"7f1aae63f0ec2436b636e1915dcb020e34881015c58b55a3fcd2c71d6070d372"
	],
	"fx.skill_cues:192:64:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_palm_cold_wave_03.png",
		"4e118a2456610c556e309702be81bb85f72e53fbfa0e56fc7ee3eef988394770",
		"cd06e8864c728b641dbbf6539c52f01f2eeab18ef01b52485e5a4b4e0fac3410"
	],
	"fx.skill_cues:0:128:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_hidden_knife_flight_00.png",
		"a397a2790803f91f16112b88b70f78d38b002cde8ea95df3dbc0351f3fa561d4",
		"e5859407c3cf2f08259c97aa73c4e1a3e7d52931657542e7390dbfad0fabf7e6"
	],
	"fx.skill_cues:64:128:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_hidden_knife_flight_01.png",
		"ed95a0e101d8997f92317f60a6543d76ad25d7ee7abb1c2e7c55e9d3b7c832f0",
		"6486d232cf61778c74d3db1128b24c90f632ccd59cb734a1fcde9fb5e3eefabd"
	],
	"fx.skill_cues:128:128:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_hidden_knife_flight_02.png",
		"1e49cd2e8a8a07923e984b2e801b10c044e5ab24c25f0273421328b1f7033439",
		"bef07da725ebca9c4f4eec44b47b114f11b3b17d7c0931b32a734c50fa473a98"
	],
	"fx.skill_cues:192:128:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_hidden_knife_flight_03.png",
		"f6fca5f13c8d43069095ccefe4689265fac9fab5e0f98fd68531b4665586a01e",
		"d23a0b77c5f0ad22f4e01055fabfef0437fd8384af2b10129e072aa0a603380a"
	],
	"fx.skill_cues:0:192:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_blade_wind_cleave_00.png",
		"9e1cccc91c98ec83457d048198b6129acc07a71173bb506e55adccb58acacf9a",
		"a52d59da0412f21b2939932729d75857f8d1f0f3a5983600cbfd630db939008e"
	],
	"fx.skill_cues:64:192:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_blade_wind_cleave_01.png",
		"9ad2bd481f4b41b5cee2604da748f14000852893889693fb651ff21a8dfde945",
		"b5af41cf14c6589a0ec686e9e590715ee67d5a9d2a7d614d45094d945db9b65d"
	],
	"fx.skill_cues:128:192:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_blade_wind_cleave_02.png",
		"d9537d1f01c692381a2b6d855a534f92cf7ce745e5b0a9d39461c95ebd971a33",
		"91738c2223d980d52294113e2948c2979c6052971775d65b8c17cd8ec749e363"
	],
	"fx.skill_cues:192:192:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_blade_wind_cleave_03.png",
		"0a0b9ea7fbc2f86cd8140893ec1e3c394e127e27aaa491102dc4917ba39198b2",
		"9147e4dcc828d8ff4082f02e9503485f80dbbe2d991909ff4b53f3a924f8eefd"
	],
	"fx.skill_cues:0:256:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_blade_pudao_chop_00.png",
		"eae630ddf57d0b4d520cbd62e0025f15cf0b174475123f5042ae1a3f71d07933",
		"47dcdac86434959e58b3c1b4306e9824163e946e59ee3d71eedb88bc934fe6a6"
	],
	"fx.skill_cues:64:256:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_blade_pudao_chop_01.png",
		"349dbb3bfd9ee87ebbb83241f72cfcfa52766b1ad6cd44e68b3f767db58b6985",
		"39f6ac4262526e3ba91b423ddf4f3ada8c7a2546987156dc53326ed0750c9679"
	],
	"fx.skill_cues:128:256:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_blade_pudao_chop_02.png",
		"8427800377d07112bf003b348e69f039baa637acddeadf901e61026e233c0d83",
		"6b4dcf7a9dead59ce91a60b1c638b143648779986ce702665a08d5299473d282"
	],
	"fx.skill_cues:192:256:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_blade_pudao_chop_03.png",
		"9cbb4943f48023a27f85dcdfd0da1cf9badb281e9b095990bb630d284745e56f",
		"66e97bdee27a438815b1508b3b0a7d0d7dbbeed24a0ba4f8e2580fab2bb07f6a"
	],
	"fx.skill_cues:0:320:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_fist_thunder_pulse_00.png",
		"38f8dfb8145d43ed43b8427a2484e73e9853e4c2d96f325039edf8aaba6c1bc7",
		"f060b8f3b504c876c8cfa698bc9243f5fb5f0139cbba99243badab954e82c879"
	],
	"fx.skill_cues:64:320:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_fist_thunder_pulse_01.png",
		"a1ef28d106ae87b1cbeec2e58180742bcc156df4f95be6a5b66e6c6abc0515e1",
		"bfed3ae5b3bf18d7f4833c451445cd59e4c775439062408d5bd671b7a2514e62"
	],
	"fx.skill_cues:128:320:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_fist_thunder_pulse_02.png",
		"1a966f5f8d3b33f4f905110541d6f40801b70b6bc1346bdf8d776d12956b9569",
		"7a13db9469b630ea59457a780dd4cc590334717a4d4f4c4b8739ea18857aeaa6"
	],
	"fx.skill_cues:192:320:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_fist_thunder_pulse_03.png",
		"ce093578a73e092fad36a5aab3e5d43caeb28666721c6d873a58eb08b73b6274",
		"dcbd2980b6a35ad50daade3f7e3723642195d56350817b7f9e51706551353982"
	],
	"fx.skill_cues:0:384:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_blade_thunder_strike_00.png",
		"d4bc22f9e445435b618d7c032ed3fb3f15027fce840592c4f1cc560fcb585267",
		"fa0edcab1bc6841f6cdbd115620a7eb98ed0f437c0919975f09086e0bdd6a8f1"
	],
	"fx.skill_cues:64:384:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_blade_thunder_strike_01.png",
		"7e3e3a34419b8aa8c36e3da83ef9dcc739897df7047fe8f622dc8a45aacbb451",
		"fd605b49fc0cf9ba4bd775bbc07e34bfa2e7af8223c0eedc092dd8cb6702f18f"
	],
	"fx.skill_cues:128:384:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_blade_thunder_strike_02.png",
		"a4fb54fa11d725cc7ee68546e86133b496b01ca3baef9cfe170524d5533e02b2",
		"8981430af210c95d7d702fcd7ee6070df7e4c5ccf5ca42f2f9533cfc8109c3ff"
	],
	"fx.skill_cues:192:384:64:64": [
		"A59_R1_ORIGINAL_CHEN_SKILL_BODY_FX_SOURCE",
		"frames/fx/fx_blade_thunder_strike_03.png",
		"be4c2032464202741d9a71bbd64ad0152e8774c60f3520252fa7a867a4c61976",
		"c44dfcb70381ee331c429e156a824e699cd17aff34f2c36f1d8f6c2d0c608a3a"
	],
	"environment.obstacles:0:0:32:32": [
		"A27_QINGHE_BATTLE_ACTION_SOURCE_V1",
		"provider/obstacles/topology.arena.qinghe_spatial_lane/market_mud.png",
		"d60c986b746c539a69ad708f7f8ef7395ea124182445300219b93b465dba8e01",
		"b37de83fb3ebaca866aad26fcb3f939872f119ea073d759338dcced9e37d400b"
	],
	"environment.obstacles:32:0:32:32": [
		"A27_QINGHE_BATTLE_ACTION_SOURCE_V1",
		"provider/obstacles/topology.arena.qinghe_spatial_lane/west_gate_post.png",
		"98cd68e920a9efd9366bacfceec0dedb1670e64189a9e17aac31f3050ef0f1f1",
		"466913a4c00881f819c41f072c8bf4f0292d44484b3a6465f57e6194931032e0"
	],
	"environment.obstacles:64:0:32:32": [
		"A27_QINGHE_BATTLE_ACTION_SOURCE_V1",
		"provider/obstacles/topology.arena.qinghe_spatial_lane/east_market_cart.png",
		"7542150077da8591fa23a7318e6069bacfaedd2fe91bbdd6484c7fff0c8aa134",
		"72a6dd8ea5b418efc40eed76bdda7e8d919e06797e60a8c61c829b0a65bbc253"
	],
	"environment.obstacles:96:0:32:32": [
		"A27_QINGHE_BATTLE_ACTION_SOURCE_V1",
		"provider/obstacles/topology.arena.qinghe_east_teahouse_floor_1/tea_counter.png",
		"5c0364646357298f564eaac4ffb884f31de9dbeb64ed760c20b4ae7ddbdab19b",
		"a9191d6198c81ad9de0395d16367dd74cf6f2cfa4af3f3d9dee449dcb6dcc83a"
	],
	"environment.obstacles:128:0:32:32": [
		"A27_QINGHE_BATTLE_ACTION_SOURCE_V1",
		"provider/obstacles/topology.arena.qinghe_east_teahouse_floor_1/teahouse_partition_upper.png",
		"fb468771953f5c116b1e8862b8a21cabb8440014543ea73db6458f1500e5814a",
		"6597344a54ae37a851c7b67bb3ae91f961f5313bb4ef552ab16f35ada962141f"
	],
	"environment.obstacles:160:0:32:32": [
		"A27_QINGHE_BATTLE_ACTION_SOURCE_V1",
		"provider/obstacles/topology.arena.qinghe_east_teahouse_floor_1/teahouse_partition_lower.png",
		"2c98bc5493e66d22009f69ec8e01a91ed075c2847cf5ad9a3c93e0d3012f0069",
		"83a73f37f8a21696f87e59382cce44f1f6b51d2aa1e066ba6e6c6d722c5a4d80"
	],
	"environment.obstacles:192:0:32:32": [
		"A27_QINGHE_BATTLE_ACTION_SOURCE_V1",
		"provider/obstacles/topology.arena.qinghe_east_teahouse_floor_1/east_tea_table.png",
		"5262296ad2a5ddf579b6bfea2f2d4db3fdcc5924da030ba7d69f5ff3fc5a67ca",
		"fddb4bcccbbf8378a667a53fa70fb6d4698aaa11e0811e0cdb203c247f57779a"
	]
}
const PROVENANCE_PROVIDER := "MIXED_PROJECT_ORIGINAL_CODE_NATIVE_AND_RETAINED_A27_PIXELLAB"
const LICENSE_LIMITATIONS := "Four new chains are original code-native source authoring and bounded technical/static source-sequence acceptance only; Retained seven A27 obstacles keep PixelLab provider terms and obstacle-specific prior limitations; no new legal inference; No assertion of exclusive ownership, public distribution clearance, current native gameplay quality, full four-reference aesthetic satisfaction or Human acceptance; A27 former actor/FX retries and artistic limitations are historical evidence, not selected new body/FX provenance; teahouse_partition_lower touches tile boundary; seamless adjacency not proved; market_mud remains near-circular"
const TRANSFORM_ALGORITHM := "Identity full RGBA copy at [0,0]; 48x48 body bottom45/pivot24,44; no resize, crop, rebase, reflection, recolor or shadow deletion; 64x64 FX; retained obstacles unchanged."


static func load_default() -> Dictionary:
	var result := {"admitted": false, "errors": PackedStringArray(), "manifest": {}, "catalog": {}}
	if not FileAccess.file_exists(MANIFEST_PATH):
		(result["errors"] as PackedStringArray).append("E_MANIFEST_MISSING: battle visual manifest is absent")
		return result
	var bytes := FileAccess.get_file_as_bytes(MANIFEST_PATH)
	if bytes.size() != MANIFEST_BYTES or _sha256(bytes) != MANIFEST_SHA256:
		(result["errors"] as PackedStringArray).append("E_MANIFEST_HASH: exact manifest bytes do not match battle runtime v1")
		return result
	var parsed: Variant = JSON.parse_string(bytes.get_string_from_utf8())
	var errors := validate_dict(parsed)
	result["errors"] = errors
	if not errors.is_empty():
		return result
	var manifest := (parsed as Dictionary).duplicate(true)
	result["admitted"] = true
	result["manifest"] = manifest
	result["catalog"] = build_catalog(manifest)
	return result


static func validate_dict(raw: Variant, file_overrides: Dictionary = {}) -> PackedStringArray:
	var errors := PackedStringArray()
	if typeof(raw) != TYPE_DICTIONARY:
		errors.append("E_SCHEMA_TYPE: battle visual manifest must be a Dictionary")
		return errors
	var manifest: Dictionary = raw
	_exact_keys(manifest, TOP_KEYS, "manifest", errors)
	if not _has_all(manifest, TOP_KEYS):
		return errors
	if not _is_int(manifest["schema_version"]) or int(manifest["schema_version"]) != SCHEMA_VERSION:
		errors.append("E_SCHEMA_VERSION: schema_version must be battle admission schema 2")
	if String(manifest["classification"]) != CLASSIFICATION:
		errors.append("E_CLASSIFICATION: classification is not runtime battle admission")
	if String(manifest["consumer"]) != CONSUMER:
		errors.append("E_CONSUMER: consumer is not the exact report-only consumer")
	if String(manifest["source_commit"]) != SOURCE_COMMIT or String(manifest["source_tree"]) != SOURCE_TREE:
		errors.append("E_BASELINE: source commit/tree do not match the sealed baseline")
	if not _is_int(manifest["report_schema_version"]) or int(manifest["report_schema_version"]) != REPORT_SCHEMA_VERSION:
		errors.append("E_REPORT_VERSION: report schema must be exactly 3")
	if not _is_int(manifest["arena_schema_version"]) or int(manifest["arena_schema_version"]) != ARENA_SCHEMA_VERSION:
		errors.append("E_ARENA_VERSION: arena schema must be exactly 2")
	if String(manifest["runtime_binding"]) != RUNTIME_BINDING:
		errors.append("E_BINDING: runtime_binding must be ADMITTED")
	if String(manifest["HUMAN_ACCEPTANCE"]) != HUMAN_ACCEPTANCE:
		errors.append("E_HUMAN_ACCEPTANCE: HUMAN_ACCEPTANCE must remain NOT_RUN")
	var file_index := _validate_files(manifest["files"], file_overrides, errors)
	_validate_namespace(file_index, file_overrides, errors)
	var images := _load_images(file_index, file_overrides, errors)
	var expected_cells := {}
	var actor_index := _validate_actors(manifest["actors"], file_index, images, expected_cells, errors)
	_validate_cues(manifest["cue_bindings"], actor_index, file_index, images, expected_cells, errors)
	_validate_obstacles(manifest["obstacle_bindings"], file_index, images, expected_cells, errors)
	_validate_provenance(manifest["provenance"], file_index, file_overrides, errors)
	_validate_atlas_map(file_index, images, expected_cells, file_overrides, errors)
	return errors


static func build_catalog(manifest: Dictionary) -> Dictionary:
	var files := {}
	for file_v in manifest.get("files", []):
		if typeof(file_v) == TYPE_DICTIONARY:
			files[String((file_v as Dictionary).get("id", ""))] = (file_v as Dictionary).duplicate(true)
	var actors := {}
	for actor_v in manifest.get("actors", []):
		if typeof(actor_v) != TYPE_DICTIONARY:
			continue
		var actor: Dictionary = actor_v
		var clips := {}
		for clip_v in actor.get("clips", []):
			if typeof(clip_v) != TYPE_DICTIONARY:
				continue
			var clip: Dictionary = (clip_v as Dictionary).duplicate(true)
			var facing_index := {}
			for facing_v in clip.get("facings", []):
				if typeof(facing_v) == TYPE_DICTIONARY:
					facing_index[String((facing_v as Dictionary).get("facing", ""))] = (facing_v as Dictionary).duplicate(true)
			clip["facings_by_id"] = facing_index
			clips[String(clip.get("id", ""))] = clip
		var indexed_actor := actor.duplicate(true)
		indexed_actor["clips_by_id"] = clips
		actors[String(actor.get("character_id", ""))] = indexed_actor
	var cues := {}
	for cue_v in manifest.get("cue_bindings", []):
		if typeof(cue_v) == TYPE_DICTIONARY:
			var cue: Dictionary = cue_v
			cues[_pair_key(String(cue.get("skill_id", "")), String(cue.get("animation_cue", "")))] = cue.duplicate(true)
	var obstacles := {}
	for obstacle_v in manifest.get("obstacle_bindings", []):
		if typeof(obstacle_v) == TYPE_DICTIONARY:
			var obstacle: Dictionary = obstacle_v
			obstacles[_pair_key(String(obstacle.get("topology_id", "")), String(obstacle.get("obstacle_key", "")))] = obstacle.duplicate(true)
	return {"files": files, "actors": actors, "cues": cues, "obstacles": obstacles}


static func _validate_files(value: Variant, overrides: Dictionary,
		errors: PackedStringArray) -> Dictionary:
	var index := {}
	if typeof(value) != TYPE_ARRAY:
		errors.append("E_FILES_TYPE: files must be an Array")
		return index
	var files: Array = value
	if files.size() != EXPECTED_PATH_BY_ID.size():
		errors.append("E_FILES_SET: files must close the exact twelve runtime payloads")
	var seen_paths := {}
	var ordered_ids := Array(EXPECTED_PATH_BY_ID.keys())
	for position in range(files.size()):
		var file_v: Variant = files[position]
		if typeof(file_v) != TYPE_DICTIONARY:
			errors.append("E_FILE_TYPE: file entry must be a Dictionary")
			continue
		var file: Dictionary = file_v
		_exact_keys(file, FILE_KEYS, "file", errors)
		if not _has_all(file, FILE_KEYS):
			continue
		var file_id := String(file["id"])
		if file_id.is_empty() or index.has(file_id):
			errors.append("E_FILE_ID: file id is empty or duplicated: %s" % file_id)
			continue
		index[file_id] = file
		if position >= ordered_ids.size() or file_id != String(ordered_ids[position]):
			errors.append("E_FILES_ORDER: file ids are missing, extra, duplicated, or reordered")
		var path := String(file["path"])
		if not _valid_asset_path(path):
			errors.append("E_PATH_TRAVERSAL: invalid battle asset path: %s" % path)
		var folded := path.to_lower()
		if seen_paths.has(folded):
			errors.append("E_PATH_DUPLICATE: duplicate case-folded path: %s" % path)
		seen_paths[folded] = true
		if not EXPECTED_PATH_BY_ID.has(file_id) or path != String(EXPECTED_PATH_BY_ID.get(file_id, "")):
			errors.append("E_FILE_PATH: file id has an unknown or wrong exact path: %s" % file_id)
		if not _valid_sha256(String(file["sha256"])) or String(file["sha256"]) != String(EXPECTED_SHA_BY_ID.get(file_id, "")):
			errors.append("E_FILE_DECLARED_HASH: file hash is not the sealed runtime v1 hash: %s" % file_id)
		if not _is_int(file["byte_count"]) or int(file["byte_count"]) != int(EXPECTED_BYTES_BY_ID.get(file_id, -1)):
			errors.append("E_FILE_DECLARED_BYTES: file byte count is not sealed: %s" % file_id)
		for field in ["media_type", "classification", "source_id", "provenance_id", "license_decision"]:
			if typeof(file[field]) != TYPE_STRING or String(file[field]).strip_edges().is_empty():
				errors.append("E_FILE_METADATA: file %s has empty %s" % [file_id, field])
		if String(file["provenance_id"]) != PROVENANCE_ID or String(file["license_decision"]) != LICENSE_DECISION:
			errors.append("E_FILE_PROVENANCE: file is outside the exact provenance/license decision: %s" % file_id)
		if String(file["source_id"]) != String(EXPECTED_SOURCE_ID_BY_FILE.get(file_id, "")):
			errors.append("E_FILE_SOURCE_ID: exact per-file source identity drifted")
		var expected_size: Array = EXPECTED_IMAGE_SIZE_BY_ID.get(file_id, [0, 0])
		if not _is_int(file["width"]) or not _is_int(file["height"]) \
				or [int(file["width"]), int(file["height"])] != expected_size:
			errors.append("E_FILE_DIMENSION_DECLARATION: file dimensions are not exact: %s" % file_id)
		if EXPECTED_IMAGE_SIZE_BY_ID.has(file_id):
			if String(file["media_type"]) != "image/png" or String(file["classification"]) != "ADMITTED_RUNTIME_ASSET":
				errors.append("E_FILE_MEDIA: atlas file is not an admitted PNG: %s" % file_id)
		elif file_id.begins_with("import."):
			if String(file["media_type"]) != "text/plain" or String(file["classification"]) != "RUNTIME_IMPORT_POLICY":
				errors.append("E_FILE_MEDIA: import sidecar metadata is wrong: %s" % file_id)
		_verify_exact_file(file, overrides, errors)
	return index


static func _verify_exact_file(file: Dictionary, overrides: Dictionary,
		errors: PackedStringArray) -> void:
	var path := String(file["path"])
	var bytes := _read_bytes(path, overrides)
	if bytes.is_empty():
		errors.append("E_FILE_MISSING: payload is absent or empty: %s" % path)
		return
	if bytes.size() != int(file["byte_count"]):
		errors.append("E_FILE_BYTES: payload byte count drift: %s" % path)
	if _sha256(bytes) != String(file["sha256"]):
		errors.append("E_FILE_HASH: payload SHA-256 drift: %s" % path)
	if overrides.is_empty() and _is_link(path):
		errors.append("E_LINK: payload is a symlink or reparse link: %s" % path)
	if path.ends_with(".png.import"):
		_verify_import_policy(path, bytes, errors)


static func _verify_import_policy(path: String, bytes: PackedByteArray,
		errors: PackedStringArray) -> void:
	var config := ConfigFile.new()
	if config.parse(bytes.get_string_from_utf8()) != OK:
		errors.append("E_IMPORT_PARSE: import sidecar cannot be parsed: %s" % path)
		return
	var png_path := path.trim_suffix(".import")
	var requirements := [
		["remap", "importer", "texture"],
		["deps", "source_file", png_path],
		["params", "compress/mode", 0],
		["params", "mipmaps/generate", false],
		["params", "process/fix_alpha_border", true],
		["params", "process/premult_alpha", false],
		["params", "process/size_limit", 0],
	]
	for requirement in requirements:
		if not config.has_section_key(String(requirement[0]), String(requirement[1])) \
				or config.get_value(String(requirement[0]), String(requirement[1])) != requirement[2]:
			errors.append("E_IMPORT_POLICY: missing exact %s/%s policy: %s" % [requirement[0], requirement[1], path])


static func _validate_namespace(file_index: Dictionary, overrides: Dictionary,
		errors: PackedStringArray) -> void:
	var expected: Array[String] = []
	for file_id_v in EXPECTED_PATH_BY_ID:
		expected.append(String(EXPECTED_PATH_BY_ID[file_id_v]))
	expected.sort()
	var actual: Array[String] = []
	if not overrides.is_empty():
		for path_v in overrides:
			actual.append(String(path_v))
	else:
		_collect_disk_files(ASSET_ROOT, actual, errors)
		actual.erase(MANIFEST_PATH)
	actual.sort()
	if actual != expected:
		errors.append("E_NAMESPACE_CLOSURE: runtime payload namespace has missing or undeclared extra files")
	if file_index.size() != EXPECTED_PATH_BY_ID.size():
		errors.append("E_NAMESPACE_MANIFEST: runtime file index is incomplete")


static func _collect_disk_files(root: String, out: Array[String],
		errors: PackedStringArray) -> void:
	var directory := DirAccess.open(root)
	if directory == null:
		errors.append("E_NAMESPACE_MISSING: battle visual asset root is absent")
		return
	directory.list_dir_begin()
	var name := directory.get_next()
	while not name.is_empty():
		if name != "." and name != "..":
			var path := root + name
			if directory.is_link(name):
				errors.append("E_LINK: namespace contains a symlink or reparse link: %s" % path)
			elif directory.current_is_dir():
				_collect_disk_files(path + "/", out, errors)
			else:
				out.append(path)
		name = directory.get_next()
	directory.list_dir_end()


static func _load_images(file_index: Dictionary, overrides: Dictionary,
		errors: PackedStringArray) -> Dictionary:
	var images := {}
	for file_id in EXPECTED_IMAGE_SIZE_BY_ID:
		if not file_index.has(file_id):
			continue
		var file: Dictionary = file_index[file_id]
		var bytes := _read_bytes(String(file["path"]), overrides)
		var image := Image.new()
		if bytes.is_empty() or image.load_png_from_buffer(bytes) != OK:
			errors.append("E_PNG_DECODE: atlas cannot be decoded: %s" % file_id)
			continue
		var size: Array = EXPECTED_IMAGE_SIZE_BY_ID[file_id]
		if image.get_width() != int(size[0]) or image.get_height() != int(size[1]):
			errors.append("E_PNG_DIMENSION: atlas dimensions drift: %s" % file_id)
			continue
		image.convert(Image.FORMAT_RGBA8)
		images[file_id] = image
	return images


static func _validate_actors(value: Variant, file_index: Dictionary, images: Dictionary,
		expected_cells: Dictionary, errors: PackedStringArray) -> Dictionary:
	var index := {}
	if typeof(value) != TYPE_ARRAY:
		errors.append("E_ACTORS_TYPE: actors must be an Array")
		return index
	var actors: Array = value
	if actors.size() != ACTOR_IDS.size():
		errors.append("E_ACTORS_SET: actors must close the exact three identities")
	var actor_hashes := {}
	for actor_position in range(actors.size()):
		var actor_v: Variant = actors[actor_position]
		if typeof(actor_v) != TYPE_DICTIONARY:
			errors.append("E_ACTOR_TYPE: actor entry must be a Dictionary")
			continue
		var actor: Dictionary = actor_v
		_exact_keys(actor, ACTOR_KEYS, "actor", errors)
		if not _has_all(actor, ACTOR_KEYS):
			continue
		var character_id := String(actor["character_id"])
		var expected_character := String(ACTOR_IDS[actor_position]) if actor_position < ACTOR_IDS.size() else ""
		var expected_file := String(ACTOR_FILE_IDS[actor_position]) if actor_position < ACTOR_FILE_IDS.size() else ""
		if character_id != expected_character or String(actor["file_id"]) != expected_file or index.has(character_id):
			errors.append("E_ACTOR_IDENTITY: actor identities/files are missing, aliased, or reordered")
		index[character_id] = actor
		if not _exact_int_array(actor["frame_size"], [48, 48]) or not _exact_int_array(actor["pivot"], [24, 44]):
			errors.append("E_ACTOR_GEOMETRY: actor frame/pivot must be 48x48 at [24,44]: %s" % character_id)
		if _strings(actor["facings"]) != Array(FACINGS):
			errors.append("E_ACTOR_FACINGS: facings must be south,west,east,north: %s" % character_id)
		if file_index.has(expected_file):
			actor_hashes[character_id] = String((file_index[expected_file] as Dictionary)["sha256"])
		_validate_actor_clips(actor, expected_file, images.get(expected_file), expected_cells, errors)
	if actor_hashes.get("npc.qinghe.a_he", "") == actor_hashes.get("npc.qinghe.shen_shuoshu", ""):
		errors.append("E_IDENTITY_ALIAS: A-He and Shen may not share atlas bytes")
	return index


static func _validate_actor_clips(actor: Dictionary, file_id: String, image_v: Variant,
		expected_cells: Dictionary, errors: PackedStringArray) -> void:
	var clips_v: Variant = actor["clips"]
	if typeof(clips_v) != TYPE_ARRAY:
		errors.append("E_CLIPS_TYPE: actor clips must be an Array")
		return
	var character_id := String(actor["character_id"])
	var required := Array(ACTOR_ROWS) if character_id == "npc.qinghe.chen_yu" else Array(RESIDENT_CLIPS)
	var clips: Array = clips_v
	var ids: Array[String] = []
	var admitted_rects := {}
	var technique_hashes := {}
	var technique_frame_hashes := {}
	for clip_position in range(clips.size()):
		var clip_v: Variant = clips[clip_position]
		if typeof(clip_v) != TYPE_DICTIONARY:
			errors.append("E_CLIP_TYPE: actor clip must be a Dictionary")
			continue
		var clip: Dictionary = clip_v
		_exact_keys(clip, CLIP_KEYS, "actor clip", errors)
		if not _has_all(clip, CLIP_KEYS):
			continue
		var clip_id := String(clip["id"])
		ids.append(clip_id)
		var row := ACTOR_ROWS.find(clip_id)
		if row < 0 or not _is_int(clip["row"]) or int(clip["row"]) != row:
			errors.append("E_CLIP_ROW: clip row is invalid: %s/%s" % [character_id, clip_id])
		var expected_fps := _clip_fps(clip_id)
		var expected_loop := clip_id in ["idle", "walk"]
		if not _is_int(clip["fps"]) or int(clip["fps"]) != expected_fps or typeof(clip["loop"]) != TYPE_BOOL or bool(clip["loop"]) != expected_loop:
			errors.append("E_CLIP_TIMING: clip FPS/loop is invalid: %s/%s" % [character_id, clip_id])
		if typeof(clip["facings"]) != TYPE_ARRAY:
			errors.append("E_CLIP_FACINGS_TYPE: clip facings must be an Array")
			continue
		var facing_entries: Array = clip["facings"]
		var facing_ids: Array[String] = []
		var all_hashes: Array[String] = []
		for facing_position in range(facing_entries.size()):
			var facing_v: Variant = facing_entries[facing_position]
			if typeof(facing_v) != TYPE_DICTIONARY:
				errors.append("E_CLIP_FACING_TYPE: clip facing must be a Dictionary")
				continue
			var facing: Dictionary = facing_v
			_exact_keys(facing, CLIP_FACING_KEYS, "clip facing", errors)
			if not _has_all(facing, CLIP_FACING_KEYS):
				continue
			var facing_id := String(facing["facing"])
			facing_ids.append(facing_id)
			var face_index := FACINGS.find(facing_id)
			var expected_frames: Array[int] = []
			if face_index >= 0:
				var count := 1 if clip_id == "idle" and character_id != "npc.qinghe.chen_yu" else 4
				for offset in count:
					expected_frames.append(face_index * 4 + offset)
			var frames := _ints(facing["frames"])
			if frames != expected_frames:
				errors.append("E_CLIP_FRAMES: clip frames are missing, duplicated, or reordered: %s/%s/%s" % [character_id, clip_id, facing_id])
			var hashes: Array[String] = []
			if image_v is Image and row >= 0:
				var image := image_v as Image
				for frame in frames:
					var rect := [frame * 48, row * 48, 48, 48]
					var hash := _validate_visible_cell(image, rect, true, "%s/%s/%s/%d" % [character_id, clip_id, facing_id, frame], errors)
					hashes.append(hash)
					var signature := _rect_signature(file_id, rect)
					admitted_rects[signature] = true
					expected_cells[signature] = {"kind": "actor", "character_id": character_id, "clip_id": clip_id, "facing": facing_id, "frame_index": frame - face_index * 4}
					if clip_id.begins_with("skill_"):
						if technique_frame_hashes.has(hash):
							errors.append("E_SKILL_FRAME_ALIAS: technique frames reuse decoded RGBA across cues")
						technique_frame_hashes[hash] = clip_id
			if String(facing["ordered_frame_rgba_sha256"]) != _ordered_hash(hashes):
				errors.append("E_CLIP_FACING_HASH: ordered facing frame hash drift: %s/%s/%s" % [character_id, clip_id, facing_id])
			all_hashes.append_array(hashes)
		if facing_ids != Array(FACINGS):
			errors.append("E_CLIP_FACING_SET: clip must close exact facing order: %s/%s" % [character_id, clip_id])
		var ordered := _ordered_hash(all_hashes)
		if String(clip["ordered_frame_rgba_sha256"]) != ordered:
			errors.append("E_CLIP_HASH: ordered clip frame hash drift: %s/%s" % [character_id, clip_id])
		if clip_id.begins_with("skill_"):
			if technique_hashes.has(ordered):
				errors.append("E_SKILL_CLIP_ALIAS: two technique body clips share ordered content")
			technique_hashes[ordered] = clip_id
	if ids != required:
		errors.append("E_CLIP_SET: actor clips are missing, extra, duplicated, or reordered: %s" % character_id)
	if character_id == "npc.qinghe.chen_yu" and technique_hashes.size() != 7:
		errors.append("E_SKILL_CLIP_SET: Chen Yu must expose seven distinct technique body clips")
	if image_v is Image:
		var atlas := image_v as Image
		for row in ACTOR_ROWS.size():
			for column in 16:
				var signature := _rect_signature(file_id, [column * 48, row * 48, 48, 48])
				if not admitted_rects.has(signature) and not _cell_is_zero(atlas, [column * 48, row * 48, 48, 48]):
					errors.append("E_UNDECLARED_ACTOR_CELL: non-transparent pixels occupy an unadmitted actor cell: %s" % signature)


static func _validate_cues(value: Variant, actor_index: Dictionary, file_index: Dictionary,
		images: Dictionary, expected_cells: Dictionary, errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY:
		errors.append("E_CUES_TYPE: cue_bindings must be an Array")
		return
	var cues: Array = value
	if cues.size() != TECHNIQUE_PAIRS.size():
		errors.append("E_CUE_SET: cue_bindings must close the exact seven pairs")
	var body_hashes := {}
	var fx_hashes := {}
	var fx_frame_hashes := {}
	var chen: Dictionary = actor_index.get("npc.qinghe.chen_yu", {})
	var clip_index := {}
	for clip_v in chen.get("clips", []):
		if typeof(clip_v) == TYPE_DICTIONARY:
			clip_index[String((clip_v as Dictionary).get("id", ""))] = clip_v
	for position in range(cues.size()):
		var cue_v: Variant = cues[position]
		if typeof(cue_v) != TYPE_DICTIONARY:
			errors.append("E_CUE_TYPE: cue binding must be a Dictionary")
			continue
		var cue: Dictionary = cue_v
		_exact_keys(cue, CUE_KEYS, "cue binding", errors)
		if not _has_all(cue, CUE_KEYS):
			continue
		if position >= TECHNIQUE_PAIRS.size():
			continue
		var expected: Array = TECHNIQUE_PAIRS[position]
		if String(cue["skill_id"]) != String(expected[0]) or String(cue["animation_cue"]) != String(expected[1]) \
				or String(cue["body_clip_id"]) != String(expected[2]) or String(cue["fx_clip_id"]) != String(expected[3]):
			errors.append("E_CUE_PAIR: skill_id/animation_cue/body/FX mapping is wrong or reordered")
		if String(cue["actor_character_id"]) != "npc.qinghe.chen_yu" or String(cue["fx_file_id"]) != "fx.skill_cues":
			errors.append("E_CUE_OWNER: technique body/FX owner is invalid")
		var body_id := String(cue["body_clip_id"])
		if not clip_index.has(body_id) or String(cue["body_ordered_frame_rgba_sha256"]) != String((clip_index.get(body_id, {}) as Dictionary).get("ordered_frame_rgba_sha256", "")):
			errors.append("E_CUE_BODY_HASH: cue body clip/hash does not match Chen Yu")
		var body_hash := String(cue["body_ordered_frame_rgba_sha256"])
		if body_hashes.has(body_hash):
			errors.append("E_CUE_BODY_ALIAS: cue body hashes must be unique")
		body_hashes[body_hash] = true
		if not _is_int(cue["fx_row"]) or int(cue["fx_row"]) != position or _ints(cue["fx_frames"]) != [0, 1, 2, 3] \
				or not _is_int(cue["fx_fps"]) or int(cue["fx_fps"]) != 12 \
				or typeof(cue["fx_loop"]) != TYPE_BOOL or bool(cue["fx_loop"]):
			errors.append("E_CUE_FX_GEOMETRY: cue FX row/frames/timing is invalid")
		var hashes: Array[String] = []
		if images.get("fx.skill_cues") is Image:
			var image := images["fx.skill_cues"] as Image
			for frame in [0, 1, 2, 3]:
				var rect := [frame * 64, position * 64, 64, 64]
				var hash := _validate_visible_cell(image, rect, false, "%s/%d" % [cue["animation_cue"], frame], errors)
				hashes.append(hash)
				if fx_frame_hashes.has(hash):
					errors.append("E_CUE_FX_FRAME_ALIAS: FX frames reuse decoded RGBA across cues")
				fx_frame_hashes[hash] = true
				expected_cells[_rect_signature("fx.skill_cues", rect)] = {"kind": "fx", "character_id": "", "clip_id": String(cue["fx_clip_id"]), "facing": "", "frame_index": frame}
		var ordered := _ordered_hash(hashes)
		if String(cue["fx_ordered_frame_rgba_sha256"]) != ordered:
			errors.append("E_CUE_FX_HASH: cue ordered FX hash drift")
		if fx_hashes.has(ordered):
			errors.append("E_CUE_FX_ALIAS: cue FX hashes must be unique")
		fx_hashes[ordered] = true
	if body_hashes.size() != 7 or fx_hashes.size() != 7:
		errors.append("E_CUE_DISTINCTNESS: seven body and FX sequences must remain distinct")
	if not file_index.has("fx.skill_cues"):
		errors.append("E_CUE_FX_FILE: FX atlas is absent")


static func _validate_obstacles(value: Variant, file_index: Dictionary, images: Dictionary,
		expected_cells: Dictionary, errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY:
		errors.append("E_OBSTACLES_TYPE: obstacle_bindings must be an Array")
		return
	var obstacles: Array = value
	if obstacles.size() != OBSTACLE_PAIRS.size():
		errors.append("E_OBSTACLE_SET: obstacle bindings must close the exact seven pairs")
	var hashes := {}
	for position in range(obstacles.size()):
		var obstacle_v: Variant = obstacles[position]
		if typeof(obstacle_v) != TYPE_DICTIONARY:
			errors.append("E_OBSTACLE_TYPE: obstacle binding must be a Dictionary")
			continue
		var obstacle: Dictionary = obstacle_v
		_exact_keys(obstacle, OBSTACLE_KEYS, "obstacle binding", errors)
		if not _has_all(obstacle, OBSTACLE_KEYS) or position >= OBSTACLE_PAIRS.size():
			continue
		var pair: Array = OBSTACLE_PAIRS[position]
		var rect := [position * 32, 0, 32, 32]
		if String(obstacle["topology_id"]) != String(pair[0]) or String(obstacle["obstacle_key"]) != String(pair[1]) \
				or String(obstacle["file_id"]) != "environment.obstacles" or not _exact_int_array(obstacle["region"], rect):
			errors.append("E_OBSTACLE_PAIR: topology/obstacle/region is wrong or reordered")
		if images.get("environment.obstacles") is Image:
			var hash := _validate_visible_cell(images["environment.obstacles"] as Image, rect, false, "%s/%s" % pair, errors)
			if hashes.has(hash):
				errors.append("E_OBSTACLE_ALIAS: obstacle cells must have distinct decoded RGBA")
			hashes[hash] = true
		expected_cells[_rect_signature("environment.obstacles", rect)] = {"kind": "obstacle", "character_id": "", "clip_id": String(pair[1]), "facing": "", "frame_index": 0}
	if hashes.size() != 7:
		errors.append("E_OBSTACLE_DISTINCTNESS: seven obstacle cells must remain distinct")
	if not file_index.has("environment.obstacles"):
		errors.append("E_OBSTACLE_FILE: obstacle atlas is absent")


static func _validate_provenance(value: Variant, file_index: Dictionary, overrides: Dictionary,
		errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_DICTIONARY:
		errors.append("E_PROVENANCE_TYPE: provenance must be a Dictionary")
		return
	var provenance: Dictionary = value
	_exact_keys(provenance, PROVENANCE_KEYS, "provenance", errors)
	if not _has_all(provenance, PROVENANCE_KEYS):
		return
	if provenance["provenance_id"] != PROVENANCE_ID or provenance["license_decision"] != LICENSE_DECISION:
		errors.append("E_PROVENANCE_DECISION: provenance/license decision is not exact")
	if provenance["provider"] != PROVENANCE_PROVIDER or provenance["provider_terms_url"] != "":
		errors.append("E_PROVENANCE_PROVIDER: mixed provider/terms are not exact")
	if provenance["atlas_map_file_id"] != "receipt.atlas_map" or provenance["provenance_file_id"] != "receipt.provenance":
		errors.append("E_PROVENANCE_FILES: provenance receipt references are invalid")
	if provenance["decision_question"] != DECISION_QUESTION or provenance["stop_line"] != STOP_LINE:
		errors.append("E_PROVENANCE_BOUNDARY: decision question or stop line drifted")
	if provenance["license_limitations"] != LICENSE_LIMITATIONS:
		errors.append("E_PROVENANCE_LIMITATIONS: original and retained obstacle limits drifted")
	if _strings(provenance["rejected_attempts_excluded"]) != Array(REJECTED_ATTEMPTS):
		errors.append("E_REJECTED_ATTEMPT: superseded source attempts are not explicitly excluded")
	if provenance["transform_algorithm"] != TRANSFORM_ALGORITHM:
		errors.append("E_TRANSFORM_POLICY: exact identity copy policy drifted")
	if typeof(provenance["source_chains"]) != TYPE_ARRAY:
		errors.append("E_SOURCE_CHAINS_TYPE: source_chains must be an Array")
	else:
		var chains: Array = provenance["source_chains"]
		if chains.size() != SOURCE_CHAINS.size():
			errors.append("E_SOURCE_CHAINS_SET: exactly five ordered source chains are required")
		for index in range(chains.size()):
			if typeof(chains[index]) != TYPE_DICTIONARY or index >= SOURCE_CHAINS.size():
				errors.append("E_SOURCE_CHAIN_TYPE: source chain entry is invalid")
				continue
			var chain: Dictionary = chains[index]
			_exact_keys(chain, SOURCE_CHAIN_KEYS, "source chain", errors)
			if not _has_all(chain, SOURCE_CHAIN_KEYS):
				continue
			var expected: Dictionary = SOURCE_CHAINS[index]
			for field in ["packet_id", "provider", "provider_terms_url", "license_decision", "selected_scope"]:
				if typeof(chain[field]) != TYPE_STRING or chain[field] != expected[field]:
					errors.append("E_SOURCE_CHAIN_VALUE: exact packet/provider/terms/license/scope drifted")
			if typeof(chain["evidence"]) != TYPE_ARRAY:
				errors.append("E_SOURCE_EVIDENCE_TYPE: evidence must be an Array")
				continue
			var evidence: Array = chain["evidence"]
			var wanted: Array = expected["evidence"]
			if evidence.size() != wanted.size():
				errors.append("E_SOURCE_EVIDENCE_SET: named evidence count/order drifted")
			for item_index in range(evidence.size()):
				if typeof(evidence[item_index]) != TYPE_DICTIONARY or item_index >= wanted.size():
					errors.append("E_SOURCE_EVIDENCE_TYPE: named evidence entry is invalid")
					continue
				var item: Dictionary = evidence[item_index]
				_exact_keys(item, EVIDENCE_KEYS, "named source evidence", errors)
				if not _has_all(item, EVIDENCE_KEYS):
					continue
				var expected_item: Dictionary = wanted[item_index]
				if typeof(item["role"]) != TYPE_STRING or item["role"] != expected_item["role"] \
						or typeof(item["sha256"]) != TYPE_STRING or item["sha256"] != expected_item["sha256"] \
						or not _is_int(item["byte_count"]) or item["byte_count"] != expected_item["byte_count"]:
					errors.append("E_SOURCE_EVIDENCE_PIN: named role/hash/bytes drifted")
	if file_index.has("receipt.provenance"):
		var text := _read_bytes(String((file_index["receipt.provenance"] as Dictionary)["path"]), overrides).get_string_from_utf8()
		for expected in SOURCE_CHAINS:
			for item in expected["evidence"]:
				if not text.contains(String(item["sha256"])) or not text.contains(String(item["role"])):
					errors.append("E_PROVENANCE_TEXT: receipt omits named source evidence")
		if not text.contains(LICENSE_DECISION) or not text.contains("HUMAN_ACCEPTANCE = NOT_RUN"):
			errors.append("E_PROVENANCE_TEXT: receipt omits license/Human boundary")


static func _validate_atlas_map(file_index: Dictionary, images: Dictionary,
		expected_cells: Dictionary, overrides: Dictionary, errors: PackedStringArray) -> void:
	if not file_index.has("receipt.atlas_map"):
		errors.append("E_ATLAS_MAP_MISSING: atlas map receipt is absent")
		return
	var bytes := _read_bytes(String((file_index["receipt.atlas_map"] as Dictionary)["path"]), overrides)
	var parsed: Variant = JSON.parse_string(bytes.get_string_from_utf8())
	if typeof(parsed) != TYPE_DICTIONARY:
		errors.append("E_ATLAS_MAP_PARSE: atlas map is not valid JSON object")
		return
	var map: Dictionary = parsed
	_exact_keys(map, MAP_TOP_KEYS, "atlas map", errors)
	if not _has_all(map, MAP_TOP_KEYS):
		return
	if not _is_int(map["schema_version"]) or int(map["schema_version"]) != 2 \
			or String(map["classification"]) != "LOSSLESS_BATTLE_RUNTIME_ATLAS_MAP":
		errors.append("E_ATLAS_MAP_SCHEMA: atlas map schema/classification is invalid")
	if not String(map["transform_algorithm"]).contains("No resize") \
			or not String(map["hash_algorithm"]).contains("row-major decoded RGBA8"):
		errors.append("E_ATLAS_MAP_POLICY: atlas map transform/hash policy is incomplete")
	_validate_map_sources(map["source_packets"], errors)
	_validate_map_atlases(map["atlases"], file_index, images, errors)
	_validate_map_cells(map["cells"], images, expected_cells, errors)


static func _validate_map_sources(value: Variant, errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY:
		errors.append("E_ATLAS_MAP_SOURCES_TYPE: source_packets must be an Array")
		return
	var sources: Array = value
	if sources.size() != SOURCE_CHAINS.size():
		errors.append("E_ATLAS_MAP_SOURCES_SET: atlas map must cite five source manifests")
	for index in range(sources.size()):
		if typeof(sources[index]) != TYPE_DICTIONARY or index >= SOURCE_CHAINS.size():
			errors.append("E_ATLAS_MAP_SOURCE_TYPE: atlas source entry is invalid")
			continue
		var source: Dictionary = sources[index]
		_exact_keys(source, MAP_SOURCE_KEYS, "atlas map source", errors)
		if not _has_all(source, MAP_SOURCE_KEYS):
			continue
		if String(source["source_packet"]) != String(SOURCE_CHAINS[index]["packet_id"]) \
				or String(source["source_manifest_sha256"]) != String(SOURCE_CHAINS[index]["evidence"][0]["sha256"]):
			errors.append("E_ATLAS_MAP_SOURCE_HASH: atlas source manifest pin drifted")


static func _validate_map_atlases(value: Variant, file_index: Dictionary, images: Dictionary,
		errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY:
		errors.append("E_ATLAS_MAP_ATLASES_TYPE: atlases must be an Array")
		return
	var atlases: Array = value
	var expected_ids := Array(ACTOR_FILE_IDS) + ["fx.skill_cues", "environment.obstacles"]
	var ids: Array[String] = []
	for atlas_v in atlases:
		if typeof(atlas_v) != TYPE_DICTIONARY:
			errors.append("E_ATLAS_MAP_ATLAS_TYPE: atlas entry must be a Dictionary")
			continue
		var atlas: Dictionary = atlas_v
		_exact_keys(atlas, MAP_ATLAS_KEYS, "atlas map atlas", errors)
		if not _has_all(atlas, MAP_ATLAS_KEYS):
			continue
		var file_id := String(atlas["file_id"])
		ids.append(file_id)
		if not file_index.has(file_id):
			errors.append("E_ATLAS_MAP_ATLAS_FILE: atlas map references unknown file")
			continue
		var file: Dictionary = file_index[file_id]
		var relative := String(file["path"]).trim_prefix(ASSET_ROOT)
		if String(atlas["path"]) != relative or String(atlas["png_sha256"]) != String(file["sha256"]) \
				or not _is_int(atlas["bytes"]) or int(atlas["bytes"]) != int(file["byte_count"]) \
				or not _is_int(atlas["width"]) or int(atlas["width"]) != int(file["width"]) \
				or not _is_int(atlas["height"]) or int(atlas["height"]) != int(file["height"]):
			errors.append("E_ATLAS_MAP_ATLAS_METADATA: atlas map file metadata drifted")
		if images.get(file_id) is Image and String(atlas["rgba_sha256"]) != _sha256((images[file_id] as Image).get_data()):
			errors.append("E_ATLAS_MAP_ATLAS_RGBA: atlas decoded RGBA hash drifted")
	if ids != expected_ids:
		errors.append("E_ATLAS_MAP_ATLAS_SET: atlas map must close exact five atlases in order")


static func _validate_map_cells(value: Variant, images: Dictionary,
		expected_cells: Dictionary, errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY:
		errors.append("E_ATLAS_MAP_CELLS_TYPE: cells must be an Array")
		return
	var cells: Array = value
	if cells.size() != 363 or expected_cells.size() != 363:
		errors.append("E_ATLAS_MAP_CELL_COUNT: atlas map must close 363 admitted cells")
	var seen := {}
	for cell_v in cells:
		if typeof(cell_v) != TYPE_DICTIONARY:
			errors.append("E_ATLAS_MAP_CELL_TYPE: map cell must be a Dictionary")
			continue
		var cell: Dictionary = cell_v
		_exact_keys(cell, MAP_CELL_KEYS, "atlas map cell", errors)
		if not _has_all(cell, MAP_CELL_KEYS):
			continue
		var rect := _ints(cell["destination_rect"])
		if rect.size() != 4 or rect[0] < 0 or rect[1] < 0 or rect[2] <= 0 or rect[3] <= 0:
			errors.append("E_ATLAS_MAP_RECT: destination rectangle is invalid")
			continue
		var file_id := String(cell["atlas_file_id"])
		var signature := _rect_signature(file_id, rect)
		if seen.has(signature):
			errors.append("E_ATLAS_MAP_DUPLICATE_CELL: destination cell is duplicated")
		seen[signature] = true
		if not expected_cells.has(signature):
			errors.append("E_ATLAS_MAP_EXTRA_CELL: destination cell is not admitted by clips/bindings")
			continue
		var expected: Dictionary = expected_cells[signature]
		for field in ["kind", "character_id", "clip_id", "facing", "frame_index"]:
			if cell[field] != expected[field]:
				errors.append("E_ATLAS_MAP_SEMANTIC: destination cell semantic mapping drifted")
		var actual_source := [cell["source_packet"], cell["source_path"], cell["source_png_sha256"], cell["source_rgba_sha256"]]
		if actual_source != EXPECTED_CELL_SOURCE_BY_DEST.get(signature, []):
			errors.append("E_ATLAS_MAP_SOURCE_TUPLE: exact selected packet/path/PNG/RGBA binding drifted")
		if cell["source_rgba_sha256"] != cell["destination_rgba_sha256"]:
			errors.append("E_ATLAS_MAP_SOURCE_IDENTITY: source and destination RGBA must be identical")
		if not _valid_source_path(String(cell["source_path"])):
			errors.append("E_ATLAS_MAP_SOURCE_PATH: source-relative path traverses or is malformed")
		for hash_field in ["source_png_sha256", "source_rgba_sha256", "destination_rgba_sha256"]:
			if not _valid_sha256(String(cell[hash_field])):
				errors.append("E_ATLAS_MAP_HASH: map cell hash is invalid")
		var translation := _ints(cell["translation"])
		if translation != [0, 0]:
			errors.append("E_ATLAS_MAP_TRANSLATION: map cell translation is not permitted")
		if images.get(file_id) is Image:
			var actual_hash := _cell_hash(images[file_id] as Image, rect)
			if actual_hash != String(cell["destination_rgba_sha256"]):
				errors.append("E_ATLAS_MAP_DESTINATION_HASH: destination cell RGBA hash drifted")
			if String(cell["kind"]) == "actor" and _cell_alpha_bottom(images[file_id] as Image, rect) != 45:
				errors.append("E_ATLAS_MAP_ACTOR_PIVOT: actor cell last occupied row is not 45")
	if seen.size() != expected_cells.size():
		errors.append("E_ATLAS_MAP_CLOSURE: atlas map misses one or more admitted cells")


static func _validate_visible_cell(image: Image, rect: Array, actor: bool, label: String,
		errors: PackedStringArray) -> String:
	var transparent := 0
	var visible := 0
	var partial := 0
	for y in range(int(rect[1]), int(rect[1]) + int(rect[3])):
		for x in range(int(rect[0]), int(rect[0]) + int(rect[2])):
			var alpha := image.get_pixel(x, y).a
			if alpha <= 0.0:
				transparent += 1
			elif alpha >= 1.0:
				visible += 1
			else:
				partial += 1
	if transparent == 0 or visible == 0 or partial != 0:
		errors.append("E_CELL_ALPHA: admitted cell must contain binary visible and transparent pixels: %s" % label)
	if actor and _cell_alpha_bottom(image, rect) != 45:
		errors.append("E_ACTOR_PIVOT_ROW: actor cell must end on local row 45: %s" % label)
	return _cell_hash(image, rect)


static func _cell_alpha_bottom(image: Image, rect: Array) -> int:
	for local_y in range(int(rect[3]) - 1, -1, -1):
		for local_x in int(rect[2]):
			if image.get_pixel(int(rect[0]) + local_x, int(rect[1]) + local_y).a > 0.0:
				return local_y
	return -1


static func _cell_is_zero(image: Image, rect: Array) -> bool:
	var region := image.get_region(Rect2i(int(rect[0]), int(rect[1]), int(rect[2]), int(rect[3])))
	region.convert(Image.FORMAT_RGBA8)
	for byte in region.get_data():
		if byte != 0:
			return false
	return true


static func _cell_hash(image: Image, rect: Array) -> String:
	var region := image.get_region(Rect2i(int(rect[0]), int(rect[1]), int(rect[2]), int(rect[3])))
	region.convert(Image.FORMAT_RGBA8)
	return _sha256(region.get_data())


static func _ordered_hash(hashes: Array[String]) -> String:
	var joined := ""
	for hash in hashes:
		joined += hash + "\n"
	return _sha256(joined.to_utf8_buffer())


static func _clip_fps(clip_id: String) -> int:
	if clip_id == "idle":
		return 4
	if clip_id == "walk":
		return 8
	if clip_id == "hit":
		return 10
	if clip_id == "down":
		return 1
	return 12


static func _rect_signature(file_id: String, rect: Array) -> String:
	return "%s:%d:%d:%d:%d" % [file_id, int(rect[0]), int(rect[1]), int(rect[2]), int(rect[3])]


static func _pair_key(first: String, second: String) -> String:
	return first + "\u001f" + second


static func _read_bytes(path: String, overrides: Dictionary) -> PackedByteArray:
	if overrides.has(path) and typeof(overrides[path]) == TYPE_PACKED_BYTE_ARRAY:
		return (overrides[path] as PackedByteArray).duplicate()
	if not overrides.is_empty():
		return PackedByteArray()
	var read_path := path
	if path.ends_with(".png.import"):
		var preserved := "res://runtime_receipts/source_imports/" + path.trim_prefix("res://")
		if FileAccess.file_exists(preserved):
			read_path = preserved
	if not FileAccess.file_exists(read_path):
		return PackedByteArray()
	return FileAccess.get_file_as_bytes(read_path)


static func _is_link(path: String) -> bool:
	var parent := path.get_base_dir()
	var directory := DirAccess.open(parent)
	return directory != null and directory.is_link(path.get_file())


static func _valid_asset_path(path: String) -> bool:
	var is_fixed_receipt := path == ASSET_ROOT + "ATLAS_MAP.json" \
		or path == ASSET_ROOT + "PROVENANCE.md"
	return (path == path.to_lower() or is_fixed_receipt) and path.begins_with(ASSET_ROOT) \
		and not path.contains("\\") and not path.contains("..") \
		and not path.trim_prefix(ASSET_ROOT).is_empty() \
		and not path.trim_prefix(ASSET_ROOT).contains("//")


static func _valid_source_path(path: String) -> bool:
	return not path.is_empty() and path == path.to_lower() and not path.contains("\\") \
		and not path.contains("..") and not path.begins_with("/") \
		and not path.contains(":") and not path.contains("//")


static func _exact_keys(value: Dictionary, expected: PackedStringArray, label: String,
		errors: PackedStringArray) -> void:
	var actual: Array[String] = []
	for key in value:
		actual.append(String(key))
	actual.sort()
	var wanted := Array(expected)
	wanted.sort()
	if actual != wanted:
		errors.append("E_EXACT_KEYS: %s keys must match the frozen schema exactly" % label)


static func _has_all(value: Dictionary, expected: PackedStringArray) -> bool:
	for key in expected:
		if not value.has(key):
			return false
	return true


static func _exact_int_array(value: Variant, expected: Array) -> bool:
	return _ints(value) == expected


static func _ints(value: Variant) -> Array[int]:
	var result: Array[int] = []
	if typeof(value) != TYPE_ARRAY:
		return result
	for component in value:
		if not _is_int(component):
			return []
		result.append(int(component))
	return result


static func _strings(value: Variant) -> Array[String]:
	var result: Array[String] = []
	if typeof(value) != TYPE_ARRAY:
		return result
	for component in value:
		if typeof(component) != TYPE_STRING:
			return []
		result.append(String(component))
	return result


static func _is_int(value: Variant) -> bool:
	return typeof(value) == TYPE_INT or (typeof(value) == TYPE_FLOAT and float(value) == float(int(value)))


static func _valid_sha256(value: String) -> bool:
	if value.length() != 64 or value != value.to_lower():
		return false
	for index in value.length():
		if not "0123456789abcdef".contains(value.substr(index, 1)):
			return false
	return true


static func _sha256(bytes: PackedByteArray) -> String:
	# HashingContext rejects an empty update even though SHA-256(empty) is well
	# defined. Malformed/partial candidates can legitimately reach an empty
	# ordered sequence, so keep validation fail-closed without emitting an
	# engine error that could interrupt unrelated report playback.
	if bytes.is_empty():
		return "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK or context.update(bytes) != OK:
		return ""
	return context.finish().hex_encode()
