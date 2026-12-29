    use gd_level::parse_level_data;

    use super::TriggerRuntime;
    use crate::triggers::TriggerScene;

    fn runtime(level: &str) -> TriggerRuntime {
        TriggerRuntime::new(TriggerScene::from_level(&parse_level_data(level)))
    }

    #[test]
    fn camera_zoom_offset_and_rotation_tween_to_targets() {
        let mut runtime = runtime(
            "kA6,0;1,1913,2,10,3,15,371,2,10,1;1,1916,2,10,3,15,28,100,29,50,10,1;1,2015,2,10,3,15,68,90,10,1;",
        );
        runtime.advance(11.0, 0.5);
        assert_eq!(runtime.camera_transform.zoom, 1.5);
        assert_eq!(runtime.camera_transform.offset, [50.0, 25.0]);
        assert_eq!(runtime.camera_transform.rotation_degrees, 45.0);
        runtime.advance(12.0, 0.5);
        assert_eq!(runtime.camera_transform.zoom, 2.0);
        assert_eq!(runtime.camera_transform.offset, [100.0, 50.0]);
        assert_eq!(runtime.camera_transform.rotation_degrees, 90.0);
    }

    #[test]
    fn camera_zoom_target_uses_original_zero_and_range_clamps() {
        for (input, expected) in [(0.0, 1.0), (-2.0, 1.0), (0.1, 0.4), (2.5, 2.5), (10.0, 3.0)] {
            let scene = TriggerScene::from_level(&parse_level_data(&format!(
                "kA6,0;1,1913,2,10,3,15,371,{input};"
            )));
            assert_eq!(scene.triggers[0].camera_zoom, expected);
        }
    }

    #[test]
    fn mode_camera_trigger_updates_exact_state_and_clamped_settings() {
        let mut with_edit = runtime(
            "kA6,0;1,2925,2,10,3,15,111,1,112,1,113,80,114,2,370,1;",
        );
        with_edit.advance(11.0, 0.0);
        assert!(with_edit.camera_free_mode);
        assert!(with_edit.camera_disable_gridsnap);
        assert_eq!(with_edit.camera_mode_easing, 40.0);
        assert_eq!(with_edit.camera_mode_padding, 1.0);

        let mut without_edit = runtime(
            "kA6,0;1,2925,2,10,3,15,111,1,113,80,114,2,370,1;",
        );
        without_edit.advance(11.0, 0.0);
        assert!(without_edit.camera_free_mode);
        assert!(without_edit.camera_disable_gridsnap);
        assert_eq!(without_edit.camera_mode_easing, 10.0);
        assert_eq!(without_edit.camera_mode_padding, 0.5);
    }

    #[test]
    fn pickup_count_and_instant_count_update_items_and_groups() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,0,57,7;1,1817,2,0,3,0,80,1,77,5;1,1611,2,1,3,0,80,1,77,5,51,7;1,1811,2,2,3,0,80,1,77,5,51,7;",
        );
        runtime.advance(0.5, 0.0);
        assert_eq!(runtime.items.get(&1), Some(&5));
        assert!(runtime.scene.objects[0].active);
        runtime.advance(1.5, 0.0);
        assert!(!runtime.scene.objects[0].active);
        runtime.set_item(1, 4.0);
        runtime.advance(2.5, 0.0);
        assert!(!runtime.scene.objects[0].active);
    }

    #[test]
    fn pickup_multiply_divide_and_override_modes() {
        let mut runtime = runtime(
            "kA6,0;1,1817,2,0,3,0,80,1,77,3;1,1817,2,1,3,0,80,1,88,1,449,2;1,1817,2,2,3,0,80,1,88,2,449,2;1,1817,2,3,3,0,80,1,139,1,77,9;",
        );
        runtime.advance(3.5, 0.0);
        assert_eq!(runtime.items.get(&1), Some(&9));
    }

    #[test]
    fn item_edit_calculates_and_assigns_item_values() {
        let mut runtime = runtime(
            "kA6,0;1,1817,2,-1,3,0,80,1,77,5;1,3619,2,0,3,0,80,1,51,2,479,2,482,3;",
        );
        runtime.advance(0.5, 0.0);
        assert_eq!(runtime.items.get(&2), Some(&10));
    }

    #[test]
    fn item_compare_spawns_true_or_false_group() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,0,57,7;1,3620,2,0,3,0,80,1,95,2,51,7,71,8,482,1;1,901,2,0,3,0,62,1,64,7,87,1,51,7,28,10;1,901,2,0,3,0,62,1,64,8,51,7,29,20;",
        );
        runtime.set_item(1, 6.0);
        runtime.set_item(2, 2.0);
        runtime.advance(0.5, 0.0);
        assert_eq!(runtime.scene.objects[0].move_offset, [10.0, 0.0]);
    }

    #[test]
    fn time_triggers_run_stop_and_spawn_groups() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,0,57,7;1,3614,2,0,3,0,80,1,51,7,473,0.5,474,1;1,901,2,0,3,0,62,1,64,7,51,7,29,20;",
        );
        runtime.advance(0.5, 0.0);
        assert!(runtime.timers[&1].running);
        runtime.advance(1.0, 0.6);
        assert_eq!(runtime.scene.objects[0].move_offset, [0.0, 20.0]);
        assert_eq!(runtime.timer_value(1), 0.5);
    }

    #[test]
    fn time_control_pauses_and_resumes_timer() {
        let mut runtime = runtime(
            "kA6,0;1,3614,2,0,3,0,80,1;1,3617,2,1,3,0,80,1;1,3617,2,2,3,0,80,1,472,1;",
        );
        runtime.advance(0.5, 0.0);
        runtime.advance(1.5, 0.5);
        assert!(!runtime.timers[&1].running);
        assert_eq!(runtime.timer_value(1), 0.5);
        runtime.advance(2.5, 0.5);
        assert!(runtime.timers[&1].running);
        runtime.advance(3.5, 0.5);
        assert_eq!(runtime.timer_value(1), 1.0);
    }

    #[test]
    fn random_trigger_selects_group_by_chance() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,0,57,7;1,1912,2,0,3,0,10,100,51,7,71,8;1,901,2,0,3,0,62,1,64,7,87,1,51,7,28,10;",
        );
        runtime.advance(0.5, 0.0);
        assert_eq!(runtime.scene.objects[0].move_offset, [10.0, 0.0]);
    }

    #[test]
    fn advanced_random_and_sequence_spawn_configured_groups() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,0,57,7;1,2068,2,0,3,0,152,7.1.8.0;1,3607,2,1,3,0,435,7.1.8.1;1,3607,2,2,3,0,435,7.1.8.1;1,901,2,0,3,0,62,1,64,7,87,1,51,7,28,10;",
        );
        runtime.advance(2.5, 0.0);
        assert_eq!(runtime.scene.objects[0].move_offset, [30.0, 0.0]);
    }

    #[test]
    fn stop_trigger_halts_tweens_owned_by_target_group() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,0,57,7;1,901,2,0,3,0,51,7,57,8,28,100,10,1;1,1616,2,0.4,3,0,51,8,580,0;",
        );
        runtime.advance_with_player(0.3, 0.0, 0.1);
        runtime.advance_with_player(0.5, 0.0, 0.1);
        let stopped = runtime.scene.objects[0].move_offset[0];
        assert!(stopped > 0.0);
        runtime.advance_with_player(0.7, 0.0, 0.1);
        runtime.advance_with_player(0.9, 0.0, 0.1);
        assert_eq!(runtime.scene.objects[0].move_offset[0], stopped);
    }

    #[test]
    fn spawn_trigger_remaps_child_target_groups() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,0,57,7;1,1,2,30,3,0,57,10;1,1268,2,0,3,0,51,9,442,7.10;1,901,2,1,3,0,51,7,57,9,62,1,28,10,29,0,10,0;",
        );
        runtime.advance_with_player(0.5, 0.0, 1.0 / 240.0);
        assert_eq!(runtime.scene.objects[0].move_offset[0], 0.0);
        assert_eq!(runtime.scene.objects[1].move_offset[0], 10.0);
    }

    #[test]
    fn follow_player_y_copies_vertical_player_movement_after_delay() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,0,57,7;1,1814,2,0,3,0,51,7,10,1,90,0.5,91,0.2;",
        );
        runtime.advance_with_player(0.5, 0.0, 0.1);
        runtime.advance_with_player(1.0, 10.0, 0.1);
        assert_eq!(runtime.scene.objects[0].move_offset[1], 0.0);
        runtime.advance_with_player(1.5, 20.0, 0.2);
        assert!((runtime.scene.objects[0].move_offset[1] - 5.0).abs() < 0.000001);
    }

    #[test]
    fn follow_trigger_copies_target_group_movement_with_modifiers() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,0,57,7;1,1,2,0,3,0,57,8;1,901,2,-10,3,0,51,7,28,10,10,1;1,1347,2,-10,3,0,51,8,71,7,10,1,72,2,73,3;",
        );
        runtime.advance(0.0, 0.5);
        assert_eq!(runtime.scene.objects[1].move_offset, [10.0, 0.0]);
        runtime.advance(0.0, 0.5);
        assert_eq!(runtime.scene.objects[1].move_offset, [20.0, 0.0]);
    }

    #[test]
    fn target_move_uses_dynamic_target_and_center_group_positions() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,20,3,0,57,7;1,1,2,5,3,0,57,8;1,1,2,0,3,0,57,9;1,901,2,-10,3,0,51,9,100,1,71,7,395,8;",
        );
        runtime.advance(0.0, 0.0);
        assert_eq!(runtime.scene.objects[2].move_offset, [15.0, 0.0]);
    }

    #[test]
    fn direction_move_scales_center_to_target_vector_to_requested_distance() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,20,3,0,57,7;1,1,2,5,3,0,57,8;1,1,2,0,3,0,57,9;1,901,2,-10,3,0,51,9,394,1,71,7,395,8,396,10;",
        );
        runtime.advance(0.0, 0.0);
        assert_eq!(runtime.scene.objects[2].move_offset, [10.0, 0.0]);
    }

    #[test]
    fn target_move_axis_filter_zeroes_unselected_component() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,20,3,30,57,7;1,1,2,5,3,10,57,8;1,1,2,0,3,0,57,9;1,901,2,-10,3,0,51,9,100,1,71,7,395,8,101,1;",
        );
        runtime.advance(0.0, 0.0);
        assert_eq!(runtime.scene.objects[2].move_offset, [15.0, 0.0]);
    }

    #[test]
    fn scale_divide_axes_reciprocal() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,0,57,7;1,2067,2,-10,3,0,51,7,150,2,151,4,153,1;",
        );
        runtime.advance(0.0, 0.0);
        assert_eq!(runtime.scene.objects[0].scale_multiplier, [0.5, 4.0]);
    }

    #[test]
    fn rotate_trigger_orbits_target_clockwise_around_center_object() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,20,3,0,57,7;1,1,2,10,3,0,57,8;1,1346,2,-10,3,0,51,7,68,90,71,8;",
        );
        runtime.advance(0.0, 0.0);
        let [x, y] = runtime.scene.objects[0].transformed_position();
        assert!((x - 10.0).abs() < 1e-9, "x={x}");
        assert!((y + 10.0).abs() < 1e-9, "y={y}");
    }

    #[test]
    fn rotate_lock_preserves_orbit_but_not_visual_rotation() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,20,3,0,57,7;1,1,2,10,3,0,57,8;1,1346,2,-10,3,0,51,7,68,90,71,8,70,1;",
        );
        runtime.advance(0.0, 0.0);
        assert_eq!(runtime.scene.objects[0].visual_rotation_offset(), 0.0);
        assert_eq!(runtime.scene.objects[0].rotation_offset, 90.0);
    }

    #[test]
    fn additive_camera_rotation_stacks_targets() {
        let mut runtime = runtime(
            "kA6,0;1,2015,2,10,3,15,68,30;1,2015,2,20,3,15,68,15,70,1;",
        );
        runtime.advance(21.0, 0.0);
        assert_eq!(runtime.camera_transform.rotation_degrees, 45.0);
    }

    #[test]
    fn crossing_move_trigger_applies_eased_incremental_deltas() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,901,2,10,3,15,51,7,28,100,29,50,10,1,30,2,85,2;",
        );
        runtime.advance(11.0, 0.5);
        assert_eq!(runtime.scene.objects[0].move_offset, [25.0, 12.5]);
        assert_eq!(runtime.active_tween_count(), 1);
        runtime.advance(12.0, 0.5);
        assert_eq!(runtime.scene.objects[0].move_offset, [100.0, 50.0]);
        assert_eq!(runtime.active_tween_count(), 0);
    }

    #[test]
    fn instant_move_rotate_and_scale_update_scene_state() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,901,2,10,3,15,51,7,28,100,29,50;1,1346,2,11,3,15,51,7,68,90;1,2067,2,12,3,15,51,7,150,2,151,3;",
        );
        runtime.advance(13.0, 0.0);
        assert_eq!(runtime.scene.objects[0].move_offset, [100.0, 50.0]);
        assert_eq!(runtime.scene.objects[0].rotation_offset, 90.0);
        assert_eq!(runtime.scene.objects[0].scale_multiplier, [2.0, 3.0]);
    }

    #[test]
    fn toggle_disables_member_triggers_and_objects() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,1049,2,5,3,15,51,9;1,901,2,6,3,15,51,7,28,100,57,9;",
        );
        runtime.advance(7.0, 0.0);
        assert_eq!(runtime.scene.objects[0].move_offset, [0.0, 0.0]);
        assert!(!runtime.scene.objects[2].active);
    }

    #[test]
    fn spawn_trigger_fires_spawn_only_group_after_delay() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,1268,2,10,3,15,51,9,63,0.5;1,901,2,100,3,15,51,7,28,100,57,9,62,1;",
        );
        runtime.advance(11.0, 0.4);
        assert_eq!(runtime.scene.objects[0].move_offset, [0.0, 0.0]);
        runtime.advance(12.0, 0.5);
        assert_eq!(runtime.scene.objects[0].move_offset, [100.0, 0.0]);
    }

    #[test]
    fn touch_trigger_activates_on_press_after_center_x_crossing() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,901,2,50,3,20,51,7,28,100,11,1,87,1;",
        );
        runtime.advance_with_player_input(51.0, 0.0, 0.0, false, false);
        assert_eq!(runtime.scene.objects[0].move_offset, [0.0, 0.0]);
        runtime.advance_with_player_input(52.0, 0.0, 0.0, true, true);
        assert_eq!(runtime.scene.objects[0].move_offset, [100.0, 0.0]);
    }

    #[test]
    fn touch_trigger_does_not_activate_before_center_x_crossing() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,901,2,50,3,20,51,7,28,100,11,1,87,1;",
        );
        runtime.advance_with_player_input(49.0, 20.0, 0.0, true, true);
        assert_eq!(runtime.scene.objects[0].move_offset, [0.0, 0.0]);
    }

    #[test]
    fn touch_toggle_switches_target_group_on_presses_after_crossing() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,1595,2,10,3,15,51,7;",
        );
        runtime.advance_with_player_input(11.0, 0.0, 0.0, true, true);
        assert!(!runtime.scene.objects[0].active);
        runtime.advance_with_player_input(12.0, 0.0, 0.0, false, false);
        assert!(!runtime.scene.objects[0].active);
        runtime.advance_with_player_input(13.0, 0.0, 0.0, true, true);
        assert!(runtime.scene.objects[0].active);
    }

    #[test]
    fn hold_touch_toggle_follows_input_state() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,1595,2,10,3,15,51,7,81,1;",
        );
        runtime.advance_with_player_input(11.0, 0.0, 0.0, false, false);
        assert!(runtime.scene.objects[0].active);
        runtime.advance_with_player_input(12.0, 0.0, 0.0, true, true);
        assert!(runtime.scene.objects[0].active);
        runtime.advance_with_player_input(13.0, 0.0, 0.0, false, false);
        assert!(!runtime.scene.objects[0].active);
    }

    #[test]
    fn collision_trigger_fires_on_player_block_overlap_entry() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,1816,2,100,3,15,80,3;1,1815,2,50,3,15,51,7,80,3,138,1;",
        );
        runtime.advance_with_player(60.0, 15.0, 0.0);
        assert!(runtime.scene.objects[0].active);
        runtime.advance_with_player(100.0, 15.0, 0.0);
        assert!(!runtime.scene.objects[0].active);
    }

    #[test]
    fn player_touch_toggle_block_fires_once_per_overlap_entry() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,3643,2,100,3,15,51,7;",
        );
        runtime.advance_with_player(100.0, 15.0, 0.0);
        assert!(!runtime.scene.objects[0].active);
        runtime.advance_with_player(101.0, 15.0, 0.0);
        assert!(!runtime.scene.objects[0].active);
    }

    #[test]
    fn alpha_trigger_tweens_group_opacity() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,1007,2,10,3,15,51,7,35,0.25,10,1;",
        );
        runtime.advance(11.0, 0.5);
        assert_eq!(runtime.group_opacity.get(&7), Some(&0.625));
        runtime.advance(12.0, 0.5);
        assert_eq!(runtime.group_opacity.get(&7), Some(&0.25));
    }
    #[test]
    fn parses_static_color_channels_and_copy_opacity() {
        let runtime = runtime(
            "kS38,1_255_2_0_3_0_6_1_7,0.5;1,1,2,0,3,15;",
        );
        let channel = runtime.color_channel(1);
        assert_eq!(channel.rgb, [1.0, 0.0, 0.0]);
    }

    #[test]
    fn instant_color_trigger_rewrites_target_channel() {
        let mut runtime = runtime(
            "kA6,0;1,899,2,10,3,15,23,1,7,255,8,0,9,0,36,1,35,0.5,17,1;",
        );
        runtime.advance(11.0, 0.0);
        let channel = runtime.color_channel(1);
        assert_eq!(channel.rgb, [1.0, 0.0, 0.0]);
        assert_eq!(channel.opacity, 0.5);
        assert!(channel.blend);
    }

    #[test]
    fn color_trigger_tweens_rgb_and_opacity() {
        let mut runtime = runtime(
            "kA6,0;1,899,2,10,3,15,23,1,7,0,8,0,9,255,36,1,35,0,10,1;",
        );
        runtime.advance(11.0, 0.5);
        let channel = runtime.color_channel(1);
        assert!((channel.rgb[0] - 0.5).abs() < 0.000001);
        assert_eq!(channel.rgb[2], 1.0);
        assert!((channel.opacity - 0.5).abs() < 0.000001);
        runtime.advance(12.0, 0.5);
        let channel = runtime.color_channel(1);
        assert_eq!(channel.rgb, [0.0, 0.0, 1.0]);
        assert_eq!(channel.opacity, 0.0);
    }

    #[test]
    fn pulse_effects_follow_fade_hold_and_fade_out_envelope() {
        let mut runtime = runtime(
            "kA6,0;1,1006,2,10,3,15,51,7,7,255,8,0,9,0,45,0.5,46,0.25,47,0.25;",
        );
        runtime.advance(11.0, 0.25);
        assert_eq!(runtime.pulses.len(), 1);
        assert_eq!(runtime.pulses[0].progress(), 0.5);
        runtime.advance(12.0, 0.5);
        assert_eq!(runtime.pulses[0].progress(), 1.0);
        runtime.advance(13.0, 0.25);
        assert_eq!(runtime.pulses.len(), 0);
    }

    #[test]
    fn player_locked_move_applies_scaled_player_delta_while_active() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,901,2,10,3,15,51,7,10,1,58,1,143,0.5;",
        );
        runtime.advance(9.0, 0.0);
        runtime.advance(11.0, 0.5);
        assert_eq!(runtime.scene.objects[0].move_offset, [1.0, 0.0]);
        runtime.advance(12.0, 0.5);
        assert_eq!(runtime.scene.objects[0].move_offset, [1.5, 0.0]);
        runtime.advance(13.0, 0.5);
        assert_eq!(runtime.scene.objects[0].move_offset, [1.5, 0.0]);
        runtime.advance(14.0, 0.5);
        assert_eq!(runtime.scene.objects[0].move_offset, [1.5, 0.0]);
    }

    #[test]
    fn copy_channels_apply_static_copy_hsv_transforms() {
        let runtime = runtime(
            "kS38,1_255_2_0_3_0_6_1_7_1|9_1_10_0a0.65a0.15a0a1_6_2;1,1,2,0,3,15;",
        );
        let channel = runtime.color_channel(2);
        assert!((channel.rgb[0] - 1.0).abs() < 0.000001);
        assert!((channel.rgb[1] - 0.35).abs() < 0.000001);
    }

    #[test]
    fn color_trigger_can_target_default_player_colors() {
        let mut runtime = runtime(
            "kS38,1_12_2_34_3_56_6_1005;1,899,2,10,3,15,23,1,15,1;",
        );
        runtime.advance(11.0, 0.0);
        let channel = runtime.color_channel(1);
        assert!((channel.rgb[0] - 12.0 / 255.0).abs() < 0.000001);
        assert!((channel.rgb[1] - 34.0 / 255.0).abs() < 0.000001);
        assert!((channel.rgb[2] - 56.0 / 255.0).abs() < 0.000001);
    }

    #[test]
    fn area_move_recomputes_distance_scaled_offsets_until_stopped() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,0,57,7;1,3006,2,10,3,15,51,7,222,100,225,5,538,-1,241,1,237,10;1,3024,2,60,3,15,225,5;",
        );
        runtime.advance(0.0, 0.0);
        runtime.advance(11.0, 0.0);
        assert!((runtime.scene.objects[0].area_move[0] - 8.9).abs() < 0.000001);
        runtime.advance(50.0, 0.0);
        assert!((runtime.scene.objects[0].area_move[0] - 5.0).abs() < 0.000001);
        runtime.advance(61.0, 0.0);
        assert!(runtime.areas.is_empty());
        assert_eq!(runtime.scene.objects[0].area_move, [0.0, 0.0]);
    }

    #[test]
    fn area_rotate_scale_and_fade_apply_distance_factors() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,50,3,0,57,7;1,3007,2,10,3,15,51,7,222,100,225,1,270,90;1,3008,2,10,3,15,51,7,222,100,225,2,233,2,235,3;1,3009,2,10,3,15,51,7,222,100,225,3,286,1,275,0.5;",
        );
        runtime.advance(50.0, 0.0);
        let object = &runtime.scene.objects[0];
        assert!((object.area_rotation - 45.0).abs() < 0.000001);
        assert!((object.area_scale[0] - 1.5).abs() < 0.000001);
        assert!((object.area_scale[1] - 2.0).abs() < 0.000001);
        assert!((object.area_opacity - 0.75).abs() < 0.000001);
    }


    #[test]
    fn area_tint_records_raw_distance_scaled_rgb_strength() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,50,3,0,57,7;1,3010,2,10,3,15,51,7,222,100,225,4,260,1,265,1;",
        );
        runtime.advance(50.0, 0.0);
        let tint = runtime.scene.objects[0].area_tints[0];
        match tint.value {
            crate::triggers::scene::AreaTintValue::Rgb { channel, strength } => {
                assert_eq!(channel, 1);
                assert!((strength - 0.5).abs() < 0.000001);
            }
            crate::triggers::scene::AreaTintValue::Hsv(_) => panic!("expected RGB tint"),
        }
        assert!(!tint.main_only);
        assert!(!tint.detail_only);
    }

    #[test]
    fn camera_locked_move_applies_scaled_camera_delta() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,901,2,10,3,15,51,7,10,1,141,1,143,0.5;",
        );
        runtime.set_camera(9.0, 0.0, 284.8, 160.0);
        runtime.advance(9.0, 0.0);
        runtime.set_camera(11.0, 0.0, 284.8, 160.0);
        runtime.advance(11.0, 0.5);
        assert_eq!(runtime.scene.objects[0].move_offset, [1.0, 0.0]);
        runtime.set_camera(12.0, 0.0, 284.8, 160.0);
        runtime.advance(12.0, 0.5);
        assert_eq!(runtime.scene.objects[0].move_offset, [1.5, 0.0]);
    }

    #[test]
    fn area_screen_anchor_uses_reported_camera_viewport() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,100,3,0,57,7;1,3006,2,10,3,15,51,7,222,100,225,5,538,-3,241,1,237,10;",
        );
        runtime.set_camera(100.0, 0.0, 50.0, 50.0);
        runtime.advance(11.0, 0.0);
        assert_eq!(runtime.scene.objects[0].area_move, [10.0, 0.0]);
        runtime.set_camera(150.0, 0.0, 50.0, 50.0);
        runtime.advance(12.0, 0.0);
        assert_eq!(runtime.scene.objects[0].area_move, [5.0, 0.0]);
    }

    #[test]
    fn environment_triggers_update_runtime_ids() {
        let level = parse_level_data(
            "kA6,0;1,3029,2,10,3,15,533,7;1,3030,2,10,3,15,533,4;1,3031,2,10,3,15,533,2;",
        );
        let mut runtime = TriggerRuntime::new(TriggerScene::from_level(&level));
        for _ in 0..10 {
            runtime.advance_with_player_input(20.0, 105.0, 1.0 / 240.0, false, false);
        }
        assert_eq!(runtime.background_id, 7);
        assert_eq!(runtime.ground_id, 4);
        assert_eq!(runtime.middleground_id, 2);
    }

    #[test]
    fn hide_and_show_player_triggers_update_visibility() {
        let level = parse_level_data("kA6,0;1,1612,2,10,3,15;1,1613,2,30,3,15;");
        let mut runtime = TriggerRuntime::new(TriggerScene::from_level(&level));
        runtime.advance_with_player_input(20.0, 105.0, 1.0 / 240.0, false, false);
        assert!(!runtime.player_visible);
        runtime.advance_with_player_input(40.0, 105.0, 1.0 / 240.0, false, false);
        assert!(runtime.player_visible);
    }

    #[test]
    fn stop_trigger_cancels_registered_death_action() {
        let level = parse_level_data(
            "kA6,0;1,1812,2,10,3,15,51,7,57,8;1,1616,2,20,3,15,51,8;1,1,2,500,3,15,57,7;",
        );
        let mut runtime = TriggerRuntime::new(TriggerScene::from_level(&level));
        runtime.advance_with_player_input(30.0, 105.0, 1.0 / 240.0, false, false);
        runtime.run_registered_death_actions();
        let target = runtime
            .scene
            .objects
            .iter()
            .find(|object| object.groups.contains(&7))
            .unwrap();
        assert!(target.active);
    }

    #[test]
    fn shake_trigger_produces_bounded_camera_offset_and_expires() {
        let level = parse_level_data("kA6,0;1,1520,2,10,3,15,10,0.1,75,12,84,0.02;");
        let mut runtime = TriggerRuntime::new(TriggerScene::from_level(&level));
        runtime.advance(11.0, 1.0 / 240.0);
        runtime.advance(11.0, 1.0 / 240.0);
        assert!(runtime.camera_shake_offset[0].abs() <= 12.0);
        assert!(runtime.camera_shake_offset[1].abs() <= 12.0);
        assert_ne!(runtime.camera_shake_offset, [0.0, 0.0]);
        for _ in 0..30 {
            runtime.advance(11.0, 1.0 / 240.0);
        }
        assert_eq!(runtime.camera_shake_offset, [0.0, 0.0]);
    }

