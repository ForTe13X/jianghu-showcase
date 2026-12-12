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


static func stream(cue: String) -> AudioStreamWAV:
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


static func play(host: Node, cue: String) -> void:
	if host == null or not is_instance_valid(host):
		return
	var player := AudioStreamPlayer.new()
	player.stream = stream(cue)
	player.finished.connect(player.queue_free)
	host.add_child(player)
	player.play()
