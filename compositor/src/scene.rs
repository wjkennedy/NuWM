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

    pub fn custom_elements(
        &mut self,
        space: &Space<Window>,
        menu_open: bool,
    ) -> Vec<SolidColorRenderElement> {
        let mut live = HashSet::new();
        let mut elements = Vec::new();

        if let Some(output) = space.outputs().next() {
            if let Some(output_geo) = space.output_geometry(output) {
                let width = output_geo.size.w;
                let height = output_geo.size.h;
                self.rect(
                    &mut elements,
                    Rectangle::new(Point::from((0, 0)), Size::from((width, 28))),
                    [0.06, 0.25, 0.38, 1.0],
                );
                self.rect(
                    &mut elements,
                    Rectangle::new(
                        Point::from((0, height.saturating_sub(72))),
                        Size::from((width, 72)),
                    ),
                    [0.04, 0.15, 0.21, 1.0],
                );

                // Vector dock tiles: these are deliberately geometry, not bitmap icons.
                for index in 0..5 {
                    let x = 18 + index * 64;
                    self.rect(
                        &mut elements,
                        Rectangle::new(Point::from((x, height - 62)), Size::from((48, 48))),
                        [0.70, 0.82, 0.84, 1.0],
                    );
                    self.rect(
                        &mut elements,
                        Rectangle::new(Point::from((x + 10, height - 52)), Size::from((28, 28))),
                        [0.10, 0.28, 0.36, 1.0],
                    );
                }

                if menu_open {
                    self.rect(
                        &mut elements,
                        Rectangle::new(Point::from((8, 30)), Size::from((260, 224))),
                        [0.88, 0.94, 0.91, 1.0],
                    );
                    for row in 0..6 {
                        self.rect(
                            &mut elements,
                            Rectangle::new(Point::from((20, 44 + row * 30)), Size::from((224, 18))),
                            if row == 0 {
                                [0.06, 0.25, 0.38, 1.0]
                            } else {
                                [0.42, 0.58, 0.60, 1.0]
                            },
                        );
                    }
                }
            }
        }

        if self.shadows {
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
                // The titlebar sits just above the client surface. The three
                // controls are simple vector rectangles for now; text and icons
                // will be layered in through the shared text renderer.
                let titlebar = Rectangle::new(
                    Point::from((location.x, location.y - 26)),
                    Size::from((size.w.max(160), 24)),
                );
                let active = self.is_active(space, window);
                self.rect(
                    &mut elements,
                    titlebar,
                    if active {
                        [0.80, 0.96, 0.91, 1.0]
                    } else {
                        [0.30, 0.48, 0.57, 1.0]
                    },
                );
                self.rect(
                    &mut elements,
                    Rectangle::new(
                        Point::from((titlebar.loc.x + titlebar.size.w - 66, titlebar.loc.y + 6)),
                        Size::from((12, 12)),
                    ),
                    [0.16, 0.32, 0.40, 1.0],
                );
                self.rect(
                    &mut elements,
                    Rectangle::new(
                        Point::from((titlebar.loc.x + titlebar.size.w - 46, titlebar.loc.y + 6)),
                        Size::from((12, 12)),
                    ),
                    [0.16, 0.32, 0.40, 1.0],
                );
                self.rect(
                    &mut elements,
                    Rectangle::new(
                        Point::from((titlebar.loc.x + titlebar.size.w - 26, titlebar.loc.y + 6)),
                        Size::from((12, 12)),
                    ),
                    [0.16, 0.32, 0.40, 1.0],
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
        }
        elements
    }

    fn is_active(&self, space: &Space<Window>, candidate: &Window) -> bool {
        space
            .elements()
            .next_back()
            .map(|top| top == candidate)
            .unwrap_or(false)
    }

    fn rect(
        &self,
        elements: &mut Vec<SolidColorRenderElement>,
        geometry: Rectangle<i32, Physical>,
        color: [f32; 4],
    ) {
        elements.push(SolidColorRenderElement::new(
            Id::new(),
            geometry,
            CommitCounter::default(),
            color,
            Kind::Unspecified,
        ));
    }
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}
