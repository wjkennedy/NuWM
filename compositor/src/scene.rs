use std::collections::{HashMap, HashSet};

use smithay::{
    backend::renderer::{
        element::{Id, Kind, solid::SolidColorRenderElement},
        utils::CommitCounter,
    },
    desktop::{Space, Window},
    reexports::wayland_server::Resource,
    utils::{Physical, Point, Rectangle, Size},
};

/// NuWM's explicit scene layer. Smithay supplies client-surface elements;
/// this layer owns desktop policy elements around them.
pub struct Scene {
    pub clear_color: [f32; 4],
    pub shadows: bool,
    shadow_state: HashMap<u32, ShadowState>,
}

struct ShadowState {
    id: Id,
    commit: CommitCounter,
    geometry: Rectangle<i32, Physical>,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            clear_color: [0.055, 0.075, 0.095, 1.0],
            shadows: true,
            shadow_state: HashMap::new(),
        }
    }

    pub fn custom_elements(&mut self, space: &Space<Window>) -> Vec<SolidColorRenderElement> {
        if !self.shadows {
            return Vec::new();
        }
        let mut live = HashSet::new();
        let mut elements = Vec::new();
        for window in space.elements() {
            let Some(surface) = window.toplevel().map(|t| t.wl_surface()) else {
                continue;
            };
            let id = surface.id().protocol_id();
            let Some(location) = space.element_location(window) else {
                continue;
            };
            let size = window.geometry().size;
            let geometry = Rectangle::new(
                Point::from((location.x + 5, location.y + 6)),
                Size::from((size.w.max(1), size.h.max(1))),
            );
            live.insert(id);
            let shadow = self.shadow_state.entry(id).or_insert_with(|| ShadowState {
                id: Id::new(),
                commit: CommitCounter::default(),
                geometry,
            });
            if shadow.geometry != geometry {
                shadow.geometry = geometry;
                shadow.commit.increment();
            }
            elements.push(SolidColorRenderElement::new(
                shadow.id.clone(),
                geometry,
                shadow.commit,
                [0.0, 0.0, 0.0, 0.28],
                Kind::Unspecified,
            ));
        }
        self.shadow_state.retain(|id, _| live.contains(id));
        elements
    }
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}
