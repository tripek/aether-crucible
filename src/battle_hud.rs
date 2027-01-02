use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{observe, Activate, Button};
use crate::combat::BattleEntity;
use crate::combatant::{Combatant, Player};
use crate::element::Element;

const HUD_BORDER: Color = Color::srgb(0.32, 0.36, 0.40);
const HUD_BG: Color = Color::srgb(0.04, 0.05, 0.06);
const HUD_BADGE_BG: Color = Color::srgb(0.08, 0.09, 0.11);
const POTION_BTN_NORMAL: Color = Color::srgb(0.14, 0.24, 0.18);
const POTION_BTN_PRESSED: Color = Color::srgb(0.24, 0.42, 0.30);
const POTION_BTN_DISABLED: Color = Color::srgb(0.08, 0.09, 0.11);

#[derive(Message, Clone, Copy)]
pub struct UsePotionCommand;
#[derive(Component)]
pub struct HudHpText;

#[derive(Component)]
pub struct HudMpText;

#[derive(Component)]
pub struct HudPotionButton;

#[derive(Component)]
pub struct HudPotionText;

pub fn spawn_battle_hud(commands: &mut Commands, battle_number: usize, player: &Combatant) {
    let elements = [
        Element::Physical,
        Element::Fire,
        Element::Ice,
        Element::Lightning,
        Element::Water,
    ];

    let active_element_bonuses: Vec<(Element, i32)> = elements
        .into_iter()
        .filter_map(|el| {
            let pct = (player.element_bonus(el) * 100.0).round() as i32;
            (pct != 0).then_some((el, pct))
        })
        .collect();

    commands.spawn((
        BattleEntity,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(14.0),
            right: Val::Px(14.0),
            ..default()
        },
        Pickable::IGNORE,
    )).with_children(|parent| {
        parent.spawn((
            BackgroundColor(HUD_BORDER),
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            Pickable::IGNORE,
        )).with_children(|frame| {
            frame.spawn((
                BackgroundColor(HUD_BG),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(16.0),
                    ..default()
                },
                Pickable::IGNORE,
            )).with_children(|bar| {
                bar.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                )).with_children(|left| {
                    left.spawn((
                        Text::new(format!("BATTLE {}", battle_number)),
                        TextFont {
                            font_size: FontSize::Px(18.0),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.9, 0.35)),
                        Pickable::IGNORE,
                    ));

                    spawn_hud_badge(
                        left,
                        format!("HP {}/{}", player.hp, player.max_hp),
                        Color::srgb(0.35, 0.95, 0.55),
                        HudHpText,
                    );

                    spawn_hud_badge(
                        left,
                        format!("MP {}/{}", player.mana, player.max_mana),
                        Color::srgb(0.35, 0.78, 1.0),
                        HudMpText,
                    );

                    left.spawn((
                        Button,
                        HudPotionButton,
                        BackgroundColor(POTION_BTN_NORMAL),
                        Node {
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                            ..default()
                        },
                        observe(
                            |_activate: On<Activate>, mut cmd: MessageWriter<UsePotionCommand>| {
                                cmd.write(UsePotionCommand);
                            },
                        ),
                    )).with_children(|btn| {
                        btn.spawn((
                            HudPotionText,
                            Text::new(format!(
                                "POTION [H] {}/{}",
                                player.potions, player.max_potions
                            )),
                            TextFont {
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.45, 1.0, 0.65)),
                            Pickable::IGNORE,
                        ));
                    });
                });

                bar.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::FlexEnd,
                        column_gap: Val::Px(8.0),
                        row_gap: Val::Px(4.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                )).with_children(|bonuses| {
                    spawn_hud_badge(
                        bonuses,
                        format!("REGEN +{} MP", player.mana_regen),
                        Color::srgb(0.55, 0.85, 1.0),
                        (),
                    );

                    if player.flat_damage_bonus != 0 {
                        spawn_hud_badge(
                            bonuses,
                            format!("ATK {:+}", player.flat_damage_bonus),
                            Color::srgb(1.0, 0.55, 0.35),
                            (),
                        );
                    }

                    for (element, pct) in active_element_bonuses {
                        spawn_hud_badge(
                            bonuses,
                            format!("{} {:+}%", element.tag(), pct),
                            element.color(),
                            (),
                        );
                    }
                });
            });
        });
    });
}

fn spawn_hud_badge<T: Bundle>(parent: &mut ChildSpawnerCommands, label: String, color: Color, text_marker: T) {
    parent
        .spawn((
            BackgroundColor(HUD_BADGE_BG),
            Node {
                padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|badge| {
            badge.spawn((
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(color),
                Pickable::IGNORE,
                text_marker
            ));
        });
}

pub fn update_battle_hud(
    player_q: Query<&Combatant, With<Player>>,
    mut hp_q: Query<&mut Text, (With<HudHpText>, Without<HudMpText>, Without<HudPotionText>)>,
    mut mp_q: Query<&mut Text, (With<HudMpText>, Without<HudHpText>, Without<HudPotionText>)>,
    mut potion_text_q: Query<(&mut Text, &mut TextColor), (With<HudPotionText>, Without<HudHpText>, Without<HudMpText>)>,
    mut potion_btn_q: Query<(Has<Pressed>, &mut BackgroundColor), With<HudPotionButton>>,
) {
    let Ok(player) = player_q.single() else {
        return;
    };

    if let Ok(mut hp_text) = hp_q.single_mut() {
        hp_text.0 = format!("HP {}/{}", player.hp, player.max_hp);
    }

    if let Ok(mut mp_text) = mp_q.single_mut() {
        mp_text.0 = format!("MP {}/{}", player.mana, player.max_mana);
    }

    let can_use = player.potions > 0 && player.is_alive() && player.hp < player.max_hp;

    if let Ok((mut text, mut color)) = potion_text_q.single_mut() {
        text.0 = format!("POTION [H] {}/{}", player.potions, player.max_potions);
        color.0 = if can_use {
            Color::srgb(0.45, 1.0, 0.65)
        } else {
            Color::srgb(0.45, 0.50, 0.55)
        };
    }

    if let Ok((pressed, mut bg)) = potion_btn_q.single_mut() {
        bg.0 = if !can_use {
            POTION_BTN_DISABLED
        } else if pressed {
            POTION_BTN_PRESSED
        } else {
            POTION_BTN_NORMAL
        };
    }
}