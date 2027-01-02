use bevy::input::mouse::MouseScrollUnit;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{ButtonPlugin, Button, observe, Activate};
use crate::attack::AttackTarget;
use crate::combatant::{Combatant, Enemy, Player};
use crate::combat::{BattleEntity, SelectedTarget};
use crate::BattlePhase;

const PANEL_BORDER: Color = Color::srgb(0.32, 0.36, 0.40);
const PANEL_BG: Color = Color::srgb(0.04, 0.05, 0.06);
const BUTTON_NORMAL: Color = Color::srgb(0.12, 0.12, 0.12);
const BUTTON_HOVER: Color = Color::srgb(0.24,0.24,0.24);
const BUTTON_PRESSED: Color = Color::srgb(0.48,0.48,0.48);
const BUTTON_DISABLED_SELECTED: Color = Color::srgb(0.2,0.1,0.1);
const STRIKE_BUTTON_HEIGHT: f32 = 54.0;
const SPELL_ROW_HEIGHT: f32 = 24.0;
const SPELL_ROW_GAP: f32 = 6.0;
pub struct SpellMenuPlugin;

impl Plugin for SpellMenuPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<ButtonPlugin>() {
            app.add_plugins(ButtonPlugin);
        }

        app
            .init_resource::<SpellMenu>()
            .add_message::<PlayerTurnCommand>()
            .add_systems(
                Update,
                (
                    navigate_spell_menu,
                    update_action_button_visuals,
                    update_inspector_ui,
                ).run_if(in_state(BattlePhase::Active))
            );
    }
}

#[derive(Resource, Default)]
pub struct SpellMenu {
    pub selected: usize,
    pub total_attacks: usize,
}

#[derive(Message, Clone, Copy)]
pub struct PlayerTurnCommand(pub usize);
#[derive(Component)]
pub struct SpellMenuUi;
#[derive(Component)]
struct SpellScrollContainer;
#[derive(Component, Clone, Copy)]
struct ActionButton {
    index: usize,
}
#[derive(Component)]
struct ActionCostText {
    index: usize,
}
#[derive(Component)]
struct ActionLabelText {
    index: usize,
}
#[derive(Component)]
struct InspectorTitleText;
#[derive(Component)]
struct InspectorStatsText;
#[derive(Component)]
struct InspectorDescText;
fn navigate_spell_menu(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<SpellMenu>,
    mut cmd: MessageWriter<PlayerTurnCommand>,
    mut scroll_q: Query<(&mut ScrollPosition, &ComputedNode), With<SpellScrollContainer>>,
) {
    let total = menu.total_attacks;
    if total == 0 {return;}

    let mut moved = false;

    if keys.just_pressed(KeyCode::ArrowUp) {
        menu.selected = (menu.selected + total - 1) % total;
        moved = true;
    } else if keys.just_pressed(KeyCode::ArrowDown) {
        menu.selected = (menu.selected + 1) % total;
        moved = true;
    } else if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        cmd.write(PlayerTurnCommand(menu.selected));
    }

    if moved {
        if let Ok((mut pos, computed)) = scroll_q.single_mut() {
            let visible_height = computed.size().y * computed.inverse_scale_factor();
            let max_scroll = (computed.content_size().y - computed.size().y).max(0.0) * computed.inverse_scale_factor();

            if menu.selected == 0 {
                pos.y = 0.0;
            } else {
                let row = (menu.selected - 1) as f32;
                let row_top = row * (SPELL_ROW_HEIGHT + SPELL_ROW_GAP);
                let row_bottom = row_top + SPELL_ROW_HEIGHT;

                if row_top < pos.y {
                    pos.y = row_top;
                } else if row_bottom > pos.y + visible_height {
                    pos.y = row_bottom - visible_height;
                }
                pos.y = pos.y.clamp(0.0, max_scroll);
            }
        }
    }
}

pub fn setup_spell_menu(
    mut commands: Commands,
    mut menu: ResMut<SpellMenu>,
    player_q: Query<&Combatant, With<Player>>,
) {
    let Ok(player) = player_q.single() else {return;};
    let Some((basic_attack,spells)) = player.attacks.split_first() else {return;};

    menu.selected = 0;
    menu.total_attacks = player.attacks.len();

    let spell_count = spells.len();

    commands.spawn((
        BattleEntity,
        SpellMenuUi,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(0.0),
            left: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(35.0),
            padding: UiRect::all(Val::Px(14.0)),
            column_gap: Val::Px(14.0),
            flex_direction: FlexDirection::Row,
            ..default()
        }
    )).with_children(|parent| {
            parent.spawn((
                BackgroundColor(PANEL_BORDER),
                Node {
                    width: Val::Percent(40.0),
                    height: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(1.5)),
                    ..default()
                }
            )).with_children(|left_frame| {
                left_frame.spawn((
                    BackgroundColor(PANEL_BG),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(10.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    }
                )).with_children(|left_panel| {
                        left_panel.spawn((
                            Button,
                            ActionButton {index: 0},
                            BackgroundColor(BUTTON_NORMAL),
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(STRIKE_BUTTON_HEIGHT),
                                flex_shrink: 0.0,
                                padding: UiRect::horizontal(Val::Px(14.0)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                ..default()
                            },
                            observe(
                                move |_over: On<PointerOver>, mut menu: ResMut<SpellMenu>| {
                                    menu.selected = 0;
                                }
                            ),
                            observe(
                                move |_activate: On<Activate>,
                                      mut menu: ResMut<SpellMenu>,
                                      mut cmd: MessageWriter<PlayerTurnCommand>| {
                                    menu.selected = 0;
                                    cmd.write(PlayerTurnCommand(0));
                                }
                            ),
                        )).with_children(|btn| {
                            btn.spawn((
                                ActionLabelText {index: 0},
                                Text::new(format!("> {}", basic_attack.name.to_uppercase())),
                                TextFont {
                                    font_size: FontSize::Px(20.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0,0.9,0.35)),
                                Pickable::IGNORE,
                            ));
                        });
                        left_panel.spawn((
                            Text::new(format!("SPELLS ({})", spell_count)),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.55,0.6,0.65)),
                        ));

                        left_panel.spawn((
                            SpellScrollContainer,
                            ScrollPosition::default(),
                            Node {
                                width: Val::Percent(100.0),
                                flex_grow:1.0,
                                min_height: Val::Px(0.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(SPELL_ROW_GAP),
                                overflow: Overflow::scroll_y(),
                                padding: UiRect::right(Val::Px(4.0)),
                                ..default()
                            },
                            observe (
                                move |scroll: On<PointerScroll>,
                                      mut scroll_q: Query<
                                          (&mut ScrollPosition, &ComputedNode), With<SpellScrollContainer>>| {
                                    let Ok((mut pos, computed)) = scroll_q.single_mut() else {return;};

                                    let dy = match scroll.unit {
                                        MouseScrollUnit::Line => scroll.y * 28.0,
                                        MouseScrollUnit::Pixel => scroll.y
                                    };
                                    let max_scroll = (computed.content_size.y - computed.size.y).max(0.0) * computed.inverse_scale_factor();
                                    pos.y = (pos.y - dy).clamp(0.0,max_scroll);
                                }
                            )
                        )).with_children(|list| {
                            for (i, spell) in spells.iter().enumerate() {
                                let attack_id = i + 1;
                                list.spawn((
                                    Button,
                                    ActionButton {index: attack_id},
                                    BackgroundColor(BUTTON_NORMAL),
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(SPELL_ROW_HEIGHT),
                                        flex_shrink: 0.0,
                                        padding: UiRect::horizontal(Val::Px(12.0)),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::SpaceBetween,
                                        ..default()
                                    },
                                    observe(
                                        move |_over: On<PointerOver>, mut menu: ResMut<SpellMenu>| {
                                            menu.selected = attack_id;
                                        }
                                    ),
                                    observe(
                                        move |_activate: On<Activate>,
                                              mut menu: ResMut<SpellMenu>,
                                              mut cmd: MessageWriter<PlayerTurnCommand>| {
                                            menu.selected = attack_id;
                                            cmd.write(PlayerTurnCommand(attack_id));
                                        }
                                    )
                                )).with_children(|row| {
                                        row.spawn((
                                            Node {
                                                column_gap: Val::Px(8.0),
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            Pickable::IGNORE,
                                        )).with_children(|left_group| {
                                            left_group.spawn((
                                                Text::new(format!("[{}]", spell.element.tag())),
                                                TextFont {
                                                    font_size: FontSize::Px(14.0),
                                                    ..default()
                                                },
                                                TextColor(spell.element.color()),
                                                Pickable::IGNORE,
                                            ));
                                            left_group.spawn((
                                                ActionLabelText {index: attack_id},
                                                Text::new(spell.name.to_uppercase()),
                                                TextFont{
                                                    font_size: FontSize::Px(16.0),
                                                    ..default()
                                                },
                                                TextColor(Color::WHITE),
                                                Pickable::IGNORE
                                            ));
                                        });
                                        row.spawn((
                                            ActionCostText {index: attack_id},
                                            Text::new(format!("{} MP", spell.mp_cost)),
                                            TextFont {
                                                font_size: FontSize::Px(15.0),
                                                ..default()
                                            },
                                            TextColor(Color::srgb(0.45,0.78,1.0)),
                                            Pickable::IGNORE,
                                        ));
                                });
                            }
                        });
                    });
            });

            parent.spawn((
                BackgroundColor(PANEL_BORDER),
                Node {
                    width: Val::Percent(60.0),
                    height: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(1.5)),
                    ..default()
                }
            )).with_children(|right_frame| {
                right_frame.spawn((
                    BackgroundColor(PANEL_BG),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(10.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    }
                )).with_children(|inspector| {
                    inspector.spawn((
                        InspectorTitleText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(22.0),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0,0.9,0.35)),
                    ));
                    inspector.spawn((
                        InspectorStatsText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(17.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.45,0.9,0.65)),
                    ));
                    inspector.spawn((
                        BackgroundColor(PANEL_BORDER),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(2.0),
                            flex_shrink: 0.0,
                            margin: UiRect::vertical(Val::Px(2.0)),
                            ..default()
                        }
                    ));
                    inspector.spawn((
                        InspectorDescText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(16.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.8,0.8,0.8)),
                    ));
                });
            });
        });
}

fn update_inspector_ui (
    menu: Res<SpellMenu>,
    target: Res<SelectedTarget>,
    player_q: Query<&Combatant, (With<Player>, Without<Enemy>)>,
    enemy_q: Query<&Combatant, (With<Enemy>, Without<Player>)>,
    mut title_q: Query<(&mut Text, &mut TextColor),(With<InspectorTitleText>, Without<InspectorDescText>, Without<InspectorStatsText>)>,
    mut stats_q: Query<(&mut Text, &mut TextColor),(With<InspectorStatsText>, Without<InspectorDescText>, Without<InspectorTitleText>)>,
    mut desc_q: Query<&mut Text,(With<InspectorDescText>, Without<InspectorTitleText>, Without<InspectorStatsText>)>,
) {
    let Ok(player) = player_q.single() else {return;};

    let Ok((mut title, mut title_color)) = title_q.single_mut() else {return;};
    let Ok((mut stats, mut stats_color)) = stats_q.single_mut() else {return;};
    let Ok(mut desc) = desc_q.single_mut() else {return;};

    let any_enemy_alive = enemy_q.iter().any(|e| e.is_alive());

    if !any_enemy_alive {
        title.0 = "Victory".to_string();
        title_color.0 = Color::srgb(0.35, 1.0, 0.55);
        stats.0 = "ALL ENEMIES DEFEATED".to_string();
        stats_color.0 = Color::srgb(0.8, 0.8, 0.8);
        desc.0 = "Press ESC to return to title".to_string();
        return;
    }

    if !player.is_alive() {
        title.0 = "GAME OVER".to_string();
        title_color.0 = Color::srgb(0.95, 0.35, 0.35);
        stats.0 = "YOU WERE DEFEATED".to_string();
        stats_color.0 = Color::srgb(0.8, 0.8, 0.8);
        desc.0 = "Press ESC to return to title".to_string();
        return;
    }

    let Some(target_entity) = target.0 else {return;};
    let Ok(enemy) = enemy_q.get(target_entity) else {return;};
    let Some(attack) = player.attacks.get(menu.selected) else {return;};

    let multiplier = attack.element.multiplier(enemy.element);
    let matchup = if multiplier >1.0 {
        "SUPER EFFECTIVE"
    } else if multiplier < 1.0 {
        "NOT EFFECTIVE"
    } else {
        "NORMAL"
    };

    title_color.0 = Color::srgb(1.0, 0.9, 0.35);

    let effective_dmg = player.effective_base_damage(attack);
    let bonus_pct = (player.element_bonus(attack.element) * 100.0).round() as i32;
    let mut parts = Vec::new();

    if player.flat_damage_bonus != 0 {
        parts.push(format!("({:+})", player.flat_damage_bonus));
    }

    if bonus_pct != 0 {
        parts.push(format!("({:+}%)", bonus_pct));
    }

    let bonus_text = if parts.is_empty() {
        String::new()
    } else {
        format!(" {}", parts.join(" "))
    };

    let target_tag = match attack.target {
        AttackTarget::Single => "",
        AttackTarget::AllEnemies => " [ALL]",
    };

    if menu.selected == 0 {
        title.0 = format!("{} [{}]", attack.name.to_uppercase(), attack.element.tag());
        stats.0 = format!("{:.1}x {}", multiplier, matchup);
        stats_color.0 = Color::srgb(0.35, 0.85, 1.0);
        desc.0 = format!("BASIC ATTACK  // DAMAGE: {}{}", effective_dmg, bonus_text);
    } else {
        title.0 = format!("{} [{}]{}  // COST: {} MP", attack.name.to_uppercase(), attack.element.tag(), target_tag, attack.mp_cost);
        if player.mana < attack.mp_cost {
            stats.0 = format!("INSUFFICIENT MP ({}/{})", player.mana, attack.mp_cost);
            stats_color.0 = Color::srgb(0.95, 0.35, 0.35);
        } else  if attack.target == AttackTarget::AllEnemies{
            stats.0 = "TARGETS ALL ENEMIES".to_string();
            stats_color.0 = Color::srgb(0.35, 0.85, 1.0);
        } else {
            stats.0 = format!("{:.1}x {}", multiplier, matchup);
            stats_color.0 = if multiplier >1.0 {
                Color::srgb(0.35, 0.95, 0.55)
            } else if multiplier < 1.0 {
                Color::srgb(0.95, 0.70, 0.30)
            } else {
                Color::srgb(0.75, 0.85, 0.95)
            };
        }

        desc.0 = format!("DAMAGE: {}{}  // MP: {}/{}", effective_dmg, bonus_text, player.mana, attack.mp_cost);
    }
}

fn update_action_button_visuals(
    menu: Res<SpellMenu>,
    player_q: Query<&Combatant, With<Player>>,
    mut button_q: Query<(&ActionButton, Has<Pressed>, &mut BackgroundColor)>,
    mut label_q: Query<(&ActionLabelText, &mut TextColor), Without<ActionCostText>>,
    mut cost_q: Query<(&ActionCostText, &mut TextColor), Without<ActionLabelText>>,
) {
    let Ok(player) = player_q.single() else {return;};

    let can_afford = |index: usize| -> bool {
        if index == 0 {true }
        else {
            player.attacks.get(index).map_or(false, |atk| player.mana >= atk.mp_cost)
        }
    };

    for (btn, pressed, mut bg) in button_q.iter_mut() {
        let affordable = can_afford(btn.index);
        let is_selected = btn.index == menu.selected;

        bg.0 = if pressed && affordable {
            BUTTON_PRESSED
        } else if is_selected && !affordable {
            BUTTON_DISABLED_SELECTED
        } else if is_selected {
            BUTTON_HOVER
        } else {
            BUTTON_NORMAL
        }
    }

    for (label, mut color) in label_q.iter_mut() {
        if label.index == 0 {
            color.0 = Color::srgb(1.0, 0.9, 0.35);
        } else if can_afford (label.index) {
            color.0 = Color::WHITE;
        } else {
            color.0 = Color::srgb(0.42,0.44,0.48);
        }
    }

    for (cost, mut color) in cost_q.iter_mut() {
        if can_afford (cost.index) {
            color.0 = Color::srgb(0.45, 0.78, 1.0);
        } else {
            color.0 = Color::srgb(0.85,0.35,0.35);
        }
    }
}