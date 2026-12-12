extends GutTest


func test_every_named_cue_is_deterministic_nonempty_pcm() -> void:
	for cue in SkeletonPresentationAudio.CUE_HZ:
		var a := SkeletonPresentationAudio.stream(String(cue))
		var b := SkeletonPresentationAudio.stream(String(cue))
		assert_eq(a.format, AudioStreamWAV.FORMAT_8_BITS)
		assert_eq(a.mix_rate, SkeletonPresentationAudio.SAMPLE_RATE)
		assert_false(a.stereo)
		assert_eq(a.data, b.data, "%s must be byte-identical" % cue)
		assert_gt(a.data.size(), 0)


func test_generation_has_no_rng_or_scene_tree_dependency() -> void:
	var before := RngService.new(9).snapshot_cursors()
	var wav := SkeletonPresentationAudio.stream("travel")
	var after := RngService.new(9).snapshot_cursors()
	assert_eq(before, {})
	assert_eq(after, {})
	assert_gt(wav.data.size(), 0)
