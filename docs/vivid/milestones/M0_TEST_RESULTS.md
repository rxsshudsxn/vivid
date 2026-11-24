# M0 native test results

VectorCraft `4fbca02f5bb2101e55c7598124a7d79a9f05ad08` on Apple silicon macOS with Rust 1.95.0. The [foundation report](M0_FOUNDATION.md#upstream-quality-gates) records the CI driver, quality gates and Clippy diagnostics.

## Native coverage

The workspace declares 104 native library, binary and integration test targets. All 104 ran. The table covers 103 targets with complete results. The import robustness harness aborted after 210 of its 251 cases passed. Counts include the 84 xtask tests once. The dedicated translation-report rerun is already included in the UI library count.

| Package | Completed / declared targets | Passed | Failed | Ignored upstream |
| --- | ---: | ---: | ---: | ---: |
| `vectorcraft` | 2 / 2 | 233 | 0 | 0 |
| `vectorcraft-affinity` | 2 / 2 | 48 | 0 | 0 |
| `vectorcraft-apischema` | 1 / 1 | 30 | 0 | 0 |
| `vectorcraft-brush` | 1 / 1 | 103 | 0 | 0 |
| `vectorcraft-cad` | 1 / 1 | 194 | 0 | 1 |
| `vectorcraft-cli` | 2 / 2 | 63 | 0 | 0 |
| `vectorcraft-color` | 1 / 1 | 246 | 0 | 0 |
| `vectorcraft-doc` | 2 / 2 | 766 | 0 | 2 |
| `vectorcraft-effects` | 2 / 2 | 936 | 0 | 2 |
| `vectorcraft-engine` | 29 / 30 | 8961 | 0 | 18 |
| `vectorcraft-eps` | 2 / 2 | 1860 | 0 | 9 |
| `vectorcraft-format` | 3 / 3 | 114 | 0 | 0 |
| `vectorcraft-geom` | 2 / 2 | 150 | 0 | 0 |
| `vectorcraft-js` | 3 / 3 | 489 | 0 | 0 |
| `vectorcraft-mcp` | 3 / 3 | 206 | 0 | 0 |
| `vectorcraft-metafile` | 1 / 1 | 97 | 0 | 1 |
| `vectorcraft-pathops` | 2 / 2 | 437 | 0 | 1 |
| `vectorcraft-pdf` | 5 / 5 | 710 | 0 | 4 |
| `vectorcraft-plugins` | 5 / 5 | 195 | 0 | 0 |
| `vectorcraft-render` | 3 / 3 | 798 | 0 | 4 |
| `vectorcraft-scriptcheck` | 1 / 1 | 104 | 0 | 0 |
| `vectorcraft-svg` | 4 / 4 | 623 | 0 | 4 |
| `vectorcraft-testkit` | 1 / 1 | 6 | 0 | 0 |
| `vectorcraft-text` | 3 / 3 | 916 | 0 | 1 |
| `vectorcraft-three-d` | 1 / 1 | 296 | 0 | 0 |
| `vectorcraft-tools` | 1 / 1 | 1420 | 0 | 5 |
| `vectorcraft-trace` | 4 / 4 | 401 | 0 | 3 |
| `vectorcraft-ui-egui` | 14 / 14 | 3836 | 23 | 0 |
| `vectorcraft-web` | 1 / 1 | 14 | 0 | 0 |
| `xtask` | 1 / 1 | 84 | 0 | 0 |
| **Total** | **103 / 104** | **24336** | **23** | **55** |

To repeat the upstream native gate, run `cargo xtask test` from the workspace root. M0 used Cargo’s built-in runner, two test threads, disabled incremental compilation and disabled dev/test debug info. To keep within the host’s storage, Cargo built the locked workspace selection and M0 ran its generated harnesses from their respective crate directories. Completed executables were removed from the temporary test build directory. The desktop argument harness ran against the built release binary. The final 409 UI cases still outstanding or previously failing were run in batches of at most twelve exact test names.

## Failing test cases

Each entry is a Rust test identifier in the target shown. For example, use `cargo test --locked -p vectorcraft-ui-egui --lib -- canvas::tests::cmd_enter_ends_text_editing_and_keeps_the_text --exact` to isolate a UI case. Use the workspace-wide gate to reproduce its original feature selection.

### vectorcraft-ui-egui · lib `vectorcraft_ui_egui`

- `canvas::tests::cmd_enter_ends_text_editing_and_keeps_the_text`
- `chrome::tests::the_app_bar_gives_up_its_right_hand_controls_in_order`
- `menus::tests::help_f1_opens_discover_without_a_document`
- `menus::tests::the_bar_starts_at_file`
- `palette::tests::a_dialog_opened_without_a_press_closes_a_flyout_the_drawer_and_a_menu`
- `palette::tests::rows_show_where_each_result_lives`
- `panels::variables::tests::the_data_set_box_refuses_an_empty_or_taken_name`
- `tests::automation::a_person_cannot_approve_an_install_question_automation_asked`
- `tests::automation::automation_cannot_approve_a_plugin_install`
- `tests::automation::automation_cannot_approve_replacing_a_plugin`
- `tests::automation::injected_keys_and_pointer_input_cannot_approve_a_plugin_install`
- `tests::picks::keyboard_shortcuts_export_text_writes_the_working_set_as_text`
- `tests::picks::the_window_stays_open_while_a_sheet_is_on_it`
- `tests::plugin_runs::installing_a_heavy_filter_asks_first`
- `tests::plugins::filter_dialog_previews_and_commits_one_undo_step`
- `tests::plugins::installing_a_plugin_over_another_module_asks_first`
- `tests::plugins::installing_a_plugin_that_lists_permissions_asks_first`
- `tests::plugins::installing_a_plugin_that_reports_progress_says_so`
- `tests::plugins::plugin_commands_are_menu_items_and_shortcut_entries`
- `tests::plugins::plugin_effects_open_the_effect_dialog_with_their_schema`
- `tests::plugins::the_install_approval_waits_again_for_a_new_question`
- `tests::selectall::the_in_window_edit_menu_acts_on_the_field_it_was_opened_from`

### vectorcraft-ui-egui · test `color_working_components`

- `picker_rgb_fields_show_working_values`

The colour picker harness reported a missing Command-key glyph before its red working-space field assertion failed. Several UI library failures involved missing menu or approval-dialog nodes. These are macOS harness observations. The independently exercised native editing and agent workflows are reported in the foundation record.

## Interrupted runs and reruns

The initial desktop argument run attempted to launch a debug binary before Cargo had linked it. All nine tests then passed against the release desktop. During a separate build, simultaneous linking and a long UI test process exhausted local storage. The following UI cases failed in an interrupted run and passed in the smaller rerun batches. The runs establish that the first outcomes were transient. The cause of each transient failure remains undetermined.

- `tests::place::a_dropped_file_of_each_library_kind_opens_in_its_destination`
- `tests::place::a_file_placed_while_idle_follows_its_changes`
- `tests::place::a_look_whose_worker_stopped_does_not_stop_later_looks`
- `tests::place::a_native_svg_drop_uses_file_open_even_with_a_path_only_handle`
- `tests::place::a_place_cursor_loaded_again_no_longer_asks_for_import_options`
- `tests::place::a_shift_click_of_the_place_cursor_asks_for_the_files_import_options`
- `tests::place::a_vectorcraft_document_places_linked_and_edit_original_opens_it`
- `tests::place::an_encrypted_pdf_in_the_place_cursor_asks_for_its_password_when_clicked`
- `tests::place::crop_image_shows_a_box_that_apply_crops_to`
- `tests::place::files_dropped_with_no_document_open_open_and_are_recent`
- `tests::place::holding_a_chord_bound_to_a_command_repeats_it_with_the_place_cursor_loaded`
- `tests::place::holding_escape_with_the_place_cursor_loaded_discards_one_file`
- `tests::place::one_file_places_centred_in_the_view_and_replace_swaps_the_selection`
- `tests::place::show_import_options_is_a_place_option_saved_with_the_preferences`

### Incomplete harness · `vectorcraft-engine-test-import_fuzz`

The harness announced 251 cases and emitted 210 passing results before exiting with signal 6. Its final log reported a stack overflow. It produced no completed suite total. The table excludes these partial counts.
