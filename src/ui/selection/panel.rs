//! The selected place: one bottom panel with its standing, its works and its actions.

use super::*;
use crate::ui::{
    dock::{self, WARNING},
    settlement::{facility_key, habitation, kind_name, order_status},
    SettlementMode,
};
use kestrum::{
    data::{economy::Habitation, world::MilitaryLayer},
    engine::VisibleCampaign,
    state::{
        construction::{ConstructionOrder, ConstructionStatus, ConstructionTarget},
        history::HistorySubject,
    },
};

/// Public facts about the selection, gathered once for every part of the panel.
struct Place<'a> {
    marker: MarkerId,
    site: Option<&'a Site>,
    is_owned: bool,
    is_besieged: bool,
    can_enter: bool,
}

pub(super) fn draw(
    ctx: &Context<'_>,
    campaign: &VisibleCampaign,
    name: &str,
    marker: MarkerId,
    site: Option<&Site>,
) -> Option<UiAction> {
    let place = Place {
        marker,
        site,
        is_owned: site.is_some_and(|site| site.controller == Some(campaign.observer)),
        is_besieged: site
            .is_some_and(|site| campaign.sieges.iter().any(|siege| siege.site == site.id)),
        can_enter: ctx.navigation.scope() == MapScope::World
            && campaign.world.is_region_available(marker),
    };
    let dock = dock::frame(ctx);
    let (label, color) = summary(ctx, campaign, &place);
    let rows = standing(ctx, campaign, &place);
    dock::line(ctx, &dock, &label, color, line_buttons(ctx, &place))
        .or_else(|| dock::heading(ctx, &dock, name, rows, UiAction::CloseSelection))
        .or_else(|| match site.filter(|_| place.is_owned) {
            Some(site) => works(ctx, campaign, site, &dock),
            None => {
                facts(ctx, &place, &dock);
                None
            }
        })
        .or_else(|| dock::actions(ctx, &dock, choices(ctx, campaign, &place)))
}

/// Size, owner, supply or claim, and condition.
fn standing(
    ctx: &Context<'_>,
    campaign: &VisibleCampaign,
    place: &Place<'_>,
) -> [(String, Color); 4] {
    let claim = campaign.world.region_control(place.marker);
    let claim_row = || {
        claim.map_or_else(String::new, |claim| {
            let owner = owner_relation(ctx, claim.political_owner, "unclaimed");
            format!("{}: {owner}", ctx.text("political_claim"))
        })
    };
    let Some(site) = place.site else {
        let contested = claim.is_some_and(|claim| claim.contested);
        let known = claim.map_or_else(String::new, |claim| {
            owner_relation(ctx, claim.political_owner, "unclaimed")
        });
        let key = if claim.is_none() {
            "map_unexplored_region"
        } else if contested {
            "contested"
        } else {
            "secure_control"
        };
        let color = if contested { WARNING } else { MUTED };
        return [
            (ctx.text("place_region"), CREAM),
            (known, MUTED),
            (ctx.text(key), color),
            (String::new(), MUTED),
        ];
    };
    let mut size = habitation(ctx, site.habitation);
    if campaign
        .factions
        .iter()
        .any(|faction| faction.capital == Some(site.id))
    {
        size = format!("{size} · {}", ctx.text("place_capital"));
    }
    let supply = if !place.is_owned {
        (claim_row(), MUTED)
    } else if campaign.supplied_sites.contains(&site.id) {
        (ctx.text("army_supplied"), MUTED)
    } else {
        (ctx.text("site_unsupplied"), WARNING)
    };
    [
        (size, CREAM),
        (owner_relation(ctx, site.controller, "uncontrolled"), MUTED),
        supply,
        condition(ctx, campaign, site, place.is_besieged),
    ]
}

/// The most pressing thing known about a place.
fn condition(
    ctx: &Context<'_>,
    campaign: &VisibleCampaign,
    site: &Site,
    is_besieged: bool,
) -> (String, Color) {
    let world = &campaign.world;
    let threat = campaign
        .threats
        .iter()
        .find(|threat| threat.site == site.id);
    let damage = world.structural_damage(site.id);
    let label = if is_besieged {
        ctx.text("siege_underway")
    } else if let Some(threat) = threat {
        threat.name.clone()
    } else if campaign.hostile_presence.contains(&site.id) {
        ctx.text("hostile_presence")
    } else if world.contested_sites.contains(&site.id) {
        ctx.text("contested")
    } else if world
        .development
        .get(&site.id)
        .is_some_and(|development| development.ruined)
    {
        ctx.text("place_ruined")
    } else if ctx
        .overview
        .and_then(|overview| overview.sites.get(&site.id))
        .is_some_and(|summary| summary.occupied)
    {
        ctx.text("occupation")
    } else if damage > 0 {
        format!("{}: {damage}%", ctx.text("settlement_damage"))
    } else {
        return (ctx.text("place_quiet"), MUTED);
    };
    (label, WARNING)
}

/// The latest result here, a border's rules, what to do here, or where the roads lead.
fn summary(ctx: &Context<'_>, campaign: &VisibleCampaign, place: &Place<'_>) -> (String, Color) {
    let Some(site) = place.site else {
        let owner = campaign
            .world
            .region_control(place.marker)
            .and_then(|claim| claim.political_owner);
        let mut rows = Vec::new();
        border_help(ctx, owner, &mut rows);
        return (rows.join(" "), CREAM);
    };
    if ctx.settlement.site == Some(site.id) && !ctx.settlement.status.is_empty() {
        return (ctx.settlement.status.clone(), BRASS);
    }
    let mut rows = Vec::new();
    border_help(ctx, site.controller, &mut rows);
    let claimant = campaign
        .world
        .region_control(site.marker)
        .and_then(|claim| claim.political_owner);
    if place.is_owned && claimant.is_some_and(|owner| owner != campaign.observer) {
        let owner = owner_relation(ctx, claimant, "unclaimed");
        rows.push(format!("{}: {owner}", ctx.text("political_claim")));
    }
    if !place.is_owned && threat_at(ctx, site).is_some() {
        rows.push(ctx.text("place_threatened"));
    } else if !place.is_owned && site.controller.is_none() {
        rows.push(ctx.text("place_unclaimed"));
    } else if rows.is_empty() {
        site_connections(ctx, site, &campaign.world, &mut rows);
    }
    (rows.join(" · "), CREAM)
}

fn line_buttons(ctx: &Context<'_>, place: &Place<'_>) -> Vec<(String, UiAction, bool)> {
    let Some(site) = place.site else {
        return Vec::new();
    };
    let history = UiAction::OpenHistory(HistorySubject::Site(site.id));
    let mut buttons = vec![(ctx.text("history"), history, true)];
    if place.is_owned {
        let can_order = ctx.campaign_view.is_some_and(|view| view.player_turn);
        let focus = UiAction::ContextSettlement(site.id, SettlementMode::Focus);
        buttons.push((ctx.text("settlement_focus"), focus, can_order));
    }
    if place.is_owned || place.is_besieged {
        buttons.push((ctx.text("armies"), UiAction::OpenArmies(site.id), true));
    }
    // A siege or threat takes the first action's place.
    let is_urgent = place.is_besieged || threat_at(ctx, site).is_some();
    if place.can_enter && is_urgent {
        let enter = UiAction::EnterRegion(place.marker);
        buttons.push((ctx.text("enter_region"), enter, true));
    }
    buttons
}

fn threat_at(ctx: &Context<'_>, site: &Site) -> Option<kestrum::state::threat::ThreatId> {
    let threats = &ctx.campaign_view?.threats;
    threats
        .iter()
        .find(|threat| threat.site == site.id)
        .map(|threat| threat.id)
}

fn choices(
    ctx: &Context<'_>,
    campaign: &VisibleCampaign,
    place: &Place<'_>,
) -> Vec<(String, UiAction, bool)> {
    let mut entries = Vec::new();
    let enter = (
        ctx.text("enter_region"),
        UiAction::EnterRegion(place.marker),
        true,
    );
    let threat = place.site.and_then(|site| threat_at(ctx, site));
    if let Some(site) = place.site.filter(|_| place.is_besieged) {
        entries.push((ctx.text("siege"), UiAction::OpenSiege(site.id), true));
    } else if let Some(threat) = threat {
        let action = UiAction::OpenThreat(threat);
        entries.push((ctx.text("clear_threat"), action, true));
    } else if place.can_enter || place.site.is_none() {
        entries.push(enter);
    }
    if let Some(site) = place.site.filter(|_| place.is_owned) {
        if entries.is_empty() && site.habitation < Habitation::City {
            let action = UiAction::ReviewCityDevelopment(site.id);
            entries.push((ctx.text("place_develop"), action, campaign.player_turn));
        }
        let recruit = UiAction::ContextRecruit(site.id);
        entries.push((ctx.text("recruit"), recruit, campaign.player_turn));
        let manage = UiAction::OpenSettlement(site.id);
        entries.push((ctx.text("settlement_manage"), manage, true));
        return entries;
    }
    let owner = place.site.and_then(|site| site.controller).or_else(|| {
        let claim = campaign.world.region_control(place.marker)?;
        claim.political_owner
    });
    if let Some(owner) = owner.filter(|owner| *owner != campaign.observer) {
        let action = UiAction::OpenKingdom(Some(owner));
        entries.push((ctx.text("kingdom"), action, true));
    }
    entries
}

/// What is known of a place that is not yours.
fn facts(ctx: &Context<'_>, place: &Place<'_>, dock: &dock::Dock) {
    let mut rows = Vec::new();
    if let Some(site) = place.site {
        if let Some(view) = ctx.campaign_view {
            site_connections(ctx, site, &view.world, &mut rows);
        }
    } else {
        region_details(ctx, place.marker, &mut rows);
    }
    let area = dock.cards;
    let mut y = area.y + 22.0;
    for row in rows {
        let left = ((area.bottom() - y) / 20.0).floor() as i32 + 1;
        if left <= 0 {
            return;
        }
        let at = vec2(area.x + 8.0, y);
        let used = dock::wrapped(ctx, &row, at, area.w - 16.0, left.min(3) as usize, CREAM);
        y += used as f32 * 20.0 + 6.0;
    }
}

/// Work under way, then what stands here, then one empty card to build more.
fn works(
    ctx: &Context<'_>,
    campaign: &VisibleCampaign,
    site: &Site,
    dock: &dock::Dock,
) -> Option<UiAction> {
    let active = ctx.state.overlay == Overlay::None;
    let mut index = 0;
    let orders = campaign.construction.iter().filter(|order| {
        order.is_open()
            && match order.target {
                ConstructionTarget::Site(id) => id == site.id,
                ConstructionTarget::Route(id) => campaign
                    .world
                    .route(id)
                    .is_some_and(|route| route.other_endpoint(site.id).is_some()),
            }
    });
    for order in orders.take(2) {
        let card = dock.card(index);
        draw_order(ctx, order, card);
        if active && actions::tapped(ctx, card) {
            return Some(UiAction::OpenSettlement(site.id));
        }
        index += 1;
    }
    let mut built = Vec::new();
    if site.military == MilitaryLayer::Fort {
        built.push(ctx.text("construction_fort"));
    }
    built.extend(site.facilities.iter().map(|it| ctx.text(facility_key(*it))));
    let room = dock::CARDS - index - 1;
    for (position, name) in built.iter().take(room).enumerate() {
        let card = dock.card(index);
        dock::card_frame(card);
        let hidden = built.len() - room.min(built.len());
        let label = if hidden > 0 && position + 1 == room {
            format!("+{}", hidden + 1)
        } else {
            name.clone()
        };
        let at = vec2(card.x + 6.0, card.y + 22.0);
        dock::wrapped(ctx, &label, at, card.w - 12.0, 2, CREAM);
        let initial = name.chars().take(1).collect::<String>();
        let mark = vec2(card.center().x, card.bottom() - 22.0);
        centered(ctx, &initial, mark, 44.0, MUTED);
        index += 1;
    }
    dock::add_card(
        ctx,
        dock.card(index),
        "settlement_build",
        campaign.player_turn,
    )
    .then_some(UiAction::ContextSettlement(site.id, SettlementMode::Build))
}

fn draw_order(ctx: &Context<'_>, order: &ConstructionOrder, card: Rect) {
    dock::card_frame(card);
    let is_paused = matches!(order.status, ConstructionStatus::Paused { .. });
    let color = if is_paused { WARNING } else { MUTED };
    let x = card.x + 6.0;
    let width = card.w - 12.0;
    let name = kind_name(ctx, order.kind);
    let used = dock::wrapped(ctx, &name, vec2(x, card.y + 22.0), width, 2, CREAM);
    let y = card.y + 22.0 + used as f32 * 20.0 + 4.0;
    let limit = ((card.bottom() - 24.0 - y) / 20.0).floor().max(0.0) as usize + 1;
    dock::wrapped(
        ctx,
        &order_status(ctx, order),
        vec2(x, y),
        width,
        limit,
        color,
    );
    let fill = Color::new(0.50, 0.39, 0.19, 1.0);
    dock::meter(ctx, card, order.progress, order.required_steps, fill);
}
