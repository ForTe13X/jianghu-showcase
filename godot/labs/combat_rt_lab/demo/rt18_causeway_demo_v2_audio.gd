extends Node
## Optional RT-18 demo sound bridge. It observes presentation and terminal facts.

const PresentationAudio = preload("res://labs/skeleton_lab/presentation_audio.gd")
const STONE_STOP_SAMPLE_RATE := 22050
const STONE_STOP_DURATION_MS := 130
const DRAFT_UI_SAMPLE_RATE := 22050
const DRAFT_UI_DURATION_MS := {"select": 96, "deselect": 82, "reorder": 112, "confirm": 164}
const CARD_RELEASE_SAMPLE_RATE := 22050
# These three scene-local PCM signatures correspond exactly to the skill-ID mapping
# in RtBattleSession.CAUSEWAY_CARD_RELEASE_CUES; no external sound assets are used.
const CARD_RELEASE_DURATION_MS := {
	"rt_causeway_bolt_release": 140,
	"rt_causeway_piercing_bolt_release": 185,
	"rt_causeway_sweeping_cut_release": 165,
}

@export var draft_ui_audio_preview := false

@onready var session: RtBattleSession = get_parent() as RtBattleSession

var _terminal_observed := false
var _draft_ui_streams: Dictionary = {}
var _card_release_streams: Dictionary = {}


func _ready() -> void:
	if session == null:
		push_warning("RT-18 demo v2 audio needs a battle session parent")
		set_process(false)
		return
	session.presentation_cue_requested.connect(_on_presentation_cue)
	if draft_ui_audio_preview:
		call_deferred("_connect_draft_feedback")


func _connect_draft_feedback() -> void:
	# The session's @onready DraftPanel reference is available after its own _ready.
	if session == null or not is_instance_valid(session) or session.draft_panel == null:
		return
	session.draft_panel.selection_changed.connect(_on_draft_selection_changed)
	session.draft_panel.order_changed.connect(_on_draft_order_changed)
	session.draft_panel.confirmation_requested.connect(_on_draft_confirmation_requested)


func _on_draft_selection_changed(is_selected: bool) -> void:
	_play_draft_ui_cue("select" if is_selected else "deselect")


func _on_draft_order_changed() -> void:
	_play_draft_ui_cue("reorder")


func _on_draft_confirmation_requested(_instance_ids: Array) -> void:
	_play_draft_ui_cue("confirm")


func _play_draft_ui_cue(kind: String) -> void:
	# Confirmation is delivered after the session's listener, which may already
	# have advanced to action. The panel signal itself identifies the UI press.
	if not draft_ui_audio_preview or session.state.is_empty():
		return
	if kind != "confirm" and String(session.state.get("phase", "")) != "draft":
		return
	var player := AudioStreamPlayer.new()
	player.stream = _draft_ui_stream(kind)
	player.volume_db = -3.0 if kind == "confirm" else -5.0
	player.finished.connect(player.queue_free)
	add_child(player)
	player.play()
	print("RT18_DEMO_V2_DRAFT_AUDIO_CUE " + JSON.stringify({
		"cue": "rt_draft_" + kind, "combat_tick": int(session.state.get("combat_tick", -1)),
	}))


func _draft_ui_stream(kind: String) -> AudioStreamWAV:
	if _draft_ui_streams.has(kind):
		return _draft_ui_streams[kind] as AudioStreamWAV
	var count: int = DRAFT_UI_SAMPLE_RATE * int(DRAFT_UI_DURATION_MS.get(kind, 96)) / 1000
	var bytes := PackedByteArray()
	bytes.resize(count * 2)
	for i in count:
		var time := float(i) / float(DRAFT_UI_SAMPLE_RATE)
		var progress := float(i) / float(count)
		var envelope := sin(PI * progress)
		var value := 0.0
		match kind:
			"select":
				var phase := TAU * (500.0 * time + 740.0 * time * time)
				value = envelope * (sin(phase) * 0.16 + sin(phase * 2.0) * 0.035) \
					* exp(-9.0 * time)
			"deselect":
				var phase := TAU * (560.0 * time - 970.0 * time * time)
				value = envelope * (sin(phase) * 0.13 + sin(phase * 1.5) * 0.025) \
					* exp(-13.0 * time)
			"reorder":
				var second_time := maxf(0.0, time - 0.048)
				var first := sin(TAU * 480.0 * time) * exp(-52.0 * time) \
					if time < 0.048 else 0.0
				var second := sin(TAU * 640.0 * second_time) * exp(-39.0 * second_time) \
					if time >= 0.048 else 0.0
				value = envelope * (first * 0.17 + second * 0.15)
			"confirm":
				var second_time := maxf(0.0, time - 0.068)
				var first := sin(TAU * 440.0 * time) * exp(-31.0 * time)
				var second := sin(TAU * 660.0 * second_time) * exp(-20.0 * second_time) \
					if time >= 0.068 else 0.0
				value = envelope * (first * 0.18 + second * 0.16)
		var sample := clampi(roundi(value * 24000.0), -32768, 32767)
		bytes[i * 2] = sample & 255
		bytes[i * 2 + 1] = (sample >> 8) & 255
	var out := AudioStreamWAV.new()
	out.format = AudioStreamWAV.FORMAT_16_BITS
	out.mix_rate = DRAFT_UI_SAMPLE_RATE
	out.stereo = false
	out.data = bytes
	_draft_ui_streams[kind] = out
	return out


func _process(_delta: float) -> void:
	if _terminal_observed or session.state.is_empty():
		return
	var result := String(session.state.get("terminal_result", ""))
	if result.is_empty():
		return
	_terminal_observed = true
	var cue := ""
	if result == "player_win":
		cue = "rt_victory"
	elif result == "enemy_win" or result == "defeat":
		cue = "rt_defeat"
	if not cue.is_empty():
		PresentationAudio.play(self, cue)
	print("RT18_DEMO_V2_AUDIO_TERMINAL " + JSON.stringify({
		"result": result, "cue": cue, "combat_tick": int(session.state.get("combat_tick", -1)),
	}))


func _on_presentation_cue(cue: String) -> void:
	if cue == "rt_stone_stop":
		_play_stone_stop()
	elif CARD_RELEASE_DURATION_MS.has(cue):
		_play_card_release(cue)
	else:
		PresentationAudio.play(self, cue)
	print("RT18_DEMO_V2_AUDIO_CUE " + JSON.stringify({
		"cue": cue, "pre_step_tick": int(session.state.get("combat_tick", -1)),
	}))


func _play_card_release(cue: String) -> void:
	var player := AudioStreamPlayer.new()
	player.stream = _card_release_stream(cue)
	player.volume_db = -4.0
	player.finished.connect(player.queue_free)
	add_child(player)
	player.play()


func _card_release_stream(cue: String) -> AudioStreamWAV:
	if _card_release_streams.has(cue):
		return _card_release_streams[cue] as AudioStreamWAV
	var count: int = CARD_RELEASE_SAMPLE_RATE * int(CARD_RELEASE_DURATION_MS[cue]) / 1000
	var bytes := PackedByteArray()
	bytes.resize(count * 2)
	for i in count:
		var time := float(i) / float(CARD_RELEASE_SAMPLE_RATE)
		var progress := float(i) / float(count)
		var envelope := sin(PI * progress)
		var value := 0.0
		match cue:
			"rt_causeway_bolt_release":
				# Short rising needle: the four-cell flying shuttle.
				var phase := TAU * (690.0 * time + 950.0 * time * time)
				value = envelope * (sin(phase) * 0.19 + sin(phase * 1.8) * 0.035) \
					* exp(-5.0 * time)
			"rt_causeway_piercing_bolt_release":
				# Lower launch with a delayed glint: the stronger five-cell shuttle.
				var phase := TAU * (255.0 * time + 610.0 * time * time)
				var glint_time := maxf(0.0, time - 0.045)
				var glint := sin(TAU * (1010.0 * glint_time + 380.0 * glint_time * glint_time)) \
					* exp(-18.0 * glint_time) if time >= 0.045 else 0.0
				value = envelope * (sin(phase) * 0.19 * exp(-5.0 * time) + glint * 0.085)
			"rt_causeway_sweeping_cut_release":
				# Wider descending swish: the adjacent sweeping blade.
				var phase := TAU * (740.0 * time - 630.0 * time * time)
				value = envelope * (sin(phase) * 0.18 + sin(phase * 0.51) * 0.045) \
					* exp(-6.0 * time)
		var sample := clampi(roundi(value * 24000.0), -32768, 32767)
		bytes[i * 2] = sample & 255
		bytes[i * 2 + 1] = (sample >> 8) & 255
	var out := AudioStreamWAV.new()
	out.format = AudioStreamWAV.FORMAT_16_BITS
	out.mix_rate = CARD_RELEASE_SAMPLE_RATE
	out.stereo = false
	out.data = bytes
	_card_release_streams[cue] = out
	return out


func _play_stone_stop() -> void:
	var player := AudioStreamPlayer.new()
	player.stream = _stone_stop_stream()
	player.finished.connect(player.queue_free)
	add_child(player)
	player.play()


func _stone_stop_stream() -> AudioStreamWAV:
	# A short, dry stone thud with a rough initial crack; deterministic presentation audio only.
	var count := STONE_STOP_SAMPLE_RATE * STONE_STOP_DURATION_MS / 1000
	var bytes := PackedByteArray()
	bytes.resize(count * 2)
	for i in count:
		var time := float(i) / float(STONE_STOP_SAMPLE_RATE)
		var attack := clampf(time / 0.0015, 0.0, 1.0)
		var thud := sin(TAU * (125.0 * time - 85.0 * time * time)) * exp(-28.0 * time)
		var grit := sin(TAU * 1280.0 * time) * sin(TAU * 2760.0 * time) * exp(-66.0 * time)
		var sample := clampi(roundi(attack * (thud * 0.41 + grit * 0.25) * 24000.0), -32768, 32767)
		bytes[i * 2] = sample & 255
		bytes[i * 2 + 1] = (sample >> 8) & 255
	var out := AudioStreamWAV.new()
	out.format = AudioStreamWAV.FORMAT_16_BITS
	out.mix_rate = STONE_STOP_SAMPLE_RATE
	out.stereo = false
	out.data = bytes
	return out
