class_name SkeletonPresentationAudio
extends RefCounted
## Tiny deterministic UI cue synthesizer for the presentation layer.
##
## Cues are authored square-wave envelopes: no RNG, no disk asset, no gameplay state, and no
## scene-tree dependency in generation. `play` only owns a transient AudioStreamPlayer child.

const SAMPLE_RATE: int = 22050
const DURATION_MS: int = 70
const CUE_HZ := {
	"confirm": 620,
	"travel": 360,
	"receipt": 760,
	"hit": 180,
	"victory": 880,
	"defeat": 120,
}
const RT_CUE_DURATION_MS := {
	"rt_release": 120, "rt_contact": 155, "rt_guard": 210,
	"rt_jing_hong_release": 260,
	"rt_rival_heavy_release": 260,
	"rt_counter": 240, "rt_guard_break": 300, "rt_victory": 470, "rt_defeat": 420,
}


static func stream(cue: String) -> AudioStreamWAV:
	if RT_CUE_DURATION_MS.has(cue):
		return _rt_combat_stream(cue)
	var hz := int(CUE_HZ.get(cue, CUE_HZ["confirm"]))
	var count := SAMPLE_RATE * DURATION_MS / 1000
	var bytes := PackedByteArray()
	bytes.resize(count)
	var fade := maxi(count / 4, 1)
	for i in count:
		var edge := mini(i, count - 1 - i)
		var amp := 34 * mini(edge, fade) / fade
		var high := ((i * hz * 2) / SAMPLE_RATE) % 2 == 0
		bytes[i] = 128 + (amp if high else -amp)
	var out := AudioStreamWAV.new()
	out.format = AudioStreamWAV.FORMAT_8_BITS
	out.mix_rate = SAMPLE_RATE
	out.stereo = false
	out.data = bytes
	return out


static func _rt_combat_stream(cue: String) -> AudioStreamWAV:
	var count := SAMPLE_RATE * int(RT_CUE_DURATION_MS[cue]) / 1000
	var bytes := PackedByteArray()
	bytes.resize(count * 2)
	for i in count:
		var time := float(i) / float(SAMPLE_RATE)
		var progress := float(i) / float(count)
		var value := 0.0
		match cue:
			"rt_release":
				var envelope := sin(PI * progress) * (1.0 - progress * 0.35)
				var phase := TAU * (720.0 * time - 1950.0 * time * time)
				value = envelope * (sin(phase) * 0.35 + sin(phase * 1.73) * 0.10)
			"rt_jing_hong_release":
				var envelope := sin(PI * progress) * (1.0 - progress * 0.20)
				var phase := TAU * (290.0 * time + 1120.0 * time * time)
				var ring := sin(TAU * 840.0 * time) * exp(-17.0 * maxf(0.0, time - 0.11)) \
					if time >= 0.11 else 0.0
				value = envelope * (sin(phase) * 0.29 + sin(phase * 1.61) * 0.09) \
					+ ring * 0.08
			"rt_rival_heavy_release":
				var envelope := sin(PI * progress) * (1.0 - progress * 0.25)
				var phase := TAU * (390.0 * time - 650.0 * time * time)
				var low_snap := clampf((time - 0.08) / 0.004, 0.0, 1.0) \
					* sin(TAU * 112.0 * time) * exp(-24.0 * maxf(0.0, time - 0.08)) \
					if time >= 0.08 else 0.0
				value = envelope * (sin(phase) * 0.30 + sin(phase * 1.42) * 0.08) \
					+ low_snap * 0.10
			"rt_contact":
				var attack := clampf(time / 0.003, 0.0, 1.0)
				var low_phase := TAU * (170.0 * time - 260.0 * time * time)
				var snap_phase := TAU * (980.0 * time - 1300.0 * time * time)
				value = attack * (sin(low_phase) * 0.42 * exp(-19.0 * time)
					+ sin(snap_phase) * 0.23 * exp(-44.0 * time))
			"rt_guard":
				var attack := clampf(time / 0.002, 0.0, 1.0)
				value = attack * (sin(TAU * 523.0 * time) * 0.25
					+ sin(TAU * 783.0 * time) * 0.20
					+ sin(TAU * 166.0 * time) * 0.12) * exp(-18.0 * time)
			"rt_counter":
				var attack := clampf(time / 0.003, 0.0, 1.0)
				var pitch := 350.0 + 850.0 * progress
				value = attack * (sin(TAU * pitch * time) * 0.36
					+ sin(TAU * pitch * 1.5 * time) * 0.10) * exp(-10.0 * time)
			"rt_guard_break":
				var attack := clampf(time / 0.002, 0.0, 1.0)
				value = attack * (sin(TAU * 240.0 * time) * 0.31
					+ sin(TAU * 341.0 * time) * 0.20
					+ sin(TAU * 619.0 * time) * 0.14) * exp(-8.0 * time)
			"rt_victory":
				var note := 392.0 if progress < 0.31 else 494.0 if progress < 0.62 else 587.0
				var envelope := sin(PI * progress) * 0.32
				value = envelope * (sin(TAU * note * time) + sin(TAU * note * 2.0 * time) * 0.16)
			"rt_defeat":
				var note := 294.0 if progress < 0.48 else 220.0
				var envelope := sin(PI * progress) * 0.28
				value = envelope * (sin(TAU * note * time) + sin(TAU * note * 0.5 * time) * 0.15)
		var sample := clampi(roundi(value * 24000.0), -32768, 32767)
		bytes[i * 2] = sample & 255
		bytes[i * 2 + 1] = (sample >> 8) & 255
	var out := AudioStreamWAV.new()
	out.format = AudioStreamWAV.FORMAT_16_BITS
	out.mix_rate = SAMPLE_RATE
	out.stereo = false
	out.data = bytes
	return out


static func play(host: Node, cue: String) -> void:
	if host == null or not is_instance_valid(host):
		return
	var player := AudioStreamPlayer.new()
	player.stream = stream(cue)
	player.finished.connect(player.queue_free)
	host.add_child(player)
	player.play()
