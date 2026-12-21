//! Index only destinations the player can reach by hand. The finder
//! changes focus, never executes an action or starts a spawn request.
use super::*;
use crate::settings::menu::finder::{Entry, Section::*, TargetRow};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::settings::menu) struct PathToRow {
    pub(in crate::settings::menu) model: Option<(u32, u64)>,
    page: usize,
    shelf: Shelf,
    world: Option<(usize, WorldView)>,
    root: usize,
    group: usize,
    at: usize,
}

impl PathToRow {
    fn root(page: usize) -> Self {
        Self {
            model: None,
            page,
            shelf: Shelf::Main,
            world: None,
            root: 0,
            group: 0,
            at: 0,
        }
    }

    pub(in crate::settings::menu) fn focus(self, s: &mut State, name: &str) -> bool {
        let list = items_in(&s.menu.spawn, self.page, self.shelf, self.world);
        // Live choices (e.g. Arm jets) may have changed since opening.
        let Some(row) = list.get(self.at) else {
            return false;
        };
        if row.name != name
            || self.model.is_some_and(
                |key| !matches!(row.action, Action::Model(m) if (m.kind, m.key) == key),
            )
        {
            return false;
        }
        s.menu.page = self.page;
        if self.page == SPAWN {
            s.menu.spawn.root = self.root;
            s.menu.spawn.group = self.group;
            jump(s, self.shelf, self.at);
        } else {
            if self.page == WORLD {
                s.menu.spawn.world_root = self.world;
            }
            s.menu.cursor[self.page] = self.at;
            s.menu.top[self.page] = self.at.saturating_sub(VISIBLE - 1);
        }
        true
    }
}

pub(in crate::settings::menu) fn collect(b: &Browser, out: &mut Vec<Entry>) {
    for (page, section) in [
        (PLAYER, People),
        (WORLD, World),
        (RIDE, Rides),
        (SPAWN, Models),
    ] {
        let base = PathToRow::root(page);
        let rows = items_in(b, page, Shelf::Main, None);
        for (root, item) in rows.iter().enumerate() {
            let focus = PathToRow { at: root, ..base };
            out.push(Entry::new(
                item.name,
                PAGE_NAMES[page],
                section,
                TargetRow::Browser(focus),
                "",
            ));
            let (path, group, children) = match item.action {
                Action::Open(Shelf::Electric) => (
                    PathToRow {
                        shelf: Shelf::Electric,
                        root,
                        ..base
                    },
                    Rides,
                    b.garage.electric_rows(),
                ),
                Action::Open(Shelf::Trips) => (
                    PathToRow {
                        shelf: Shelf::Trips,
                        root,
                        ..base
                    },
                    World,
                    items_in(b, SPAWN, Shelf::Trips, None),
                ),
                Action::Teleport | Action::Cases | Action::MyScenes => {
                    let view = match item.action {
                        Action::Teleport => WorldView::Teleport,
                        Action::MyScenes => WorldView::MyScenes,
                        _ => WorldView::Cases,
                    };
                    let world = Some((root, view));
                    (
                        PathToRow { world, ..base },
                        World,
                        items_in(b, WORLD, Shelf::Main, world),
                    )
                }
                Action::Open(Shelf::Groups(k)) => {
                    let parent = PathToRow {
                        shelf: Shelf::Groups(k),
                        root,
                        ..base
                    };
                    let groups = items_in(b, SPAWN, parent.shelf, None);
                    for (group, row) in groups.iter().enumerate() {
                        let target = PathToRow {
                            at: group,
                            ..parent
                        };
                        out.push(Entry::new(
                            row.name,
                            item.name,
                            Models,
                            TargetRow::Browser(target),
                            "",
                        ));
                        if let Action::Open(shelf @ Shelf::Models(..)) = row.action {
                            let models = items_in(b, SPAWN, shelf, None);
                            for (at, r) in models.iter().enumerate() {
                                if let Action::Model(m) = r.action {
                                    let target = PathToRow {
                                        model: Some((m.kind, m.key)),
                                        shelf,
                                        group,
                                        at,
                                        ..parent
                                    };
                                    out.push(Entry::new(
                                        m.name,
                                        m.group,
                                        Models,
                                        TargetRow::Browser(target),
                                        m.code,
                                    ));
                                }
                            }
                        }
                    }
                    continue;
                }
                _ => continue,
            };
            for (at, child) in children.iter().enumerate() {
                let target = PathToRow { at, ..path };
                out.push(Entry::new(
                    child.name,
                    item.name,
                    group,
                    TargetRow::Browser(target),
                    "",
                ));
            }
        }
    }
}
