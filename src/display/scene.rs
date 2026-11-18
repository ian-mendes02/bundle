use crate::domain::packing::{Package, PackingResult, ReadonlyContainer};
use std::error::Error;
use std::f32;
use three_d::*;

pub fn show(result: &PackingResult) -> Result<(), Box<dyn Error>> {
    let window = Window::new(WindowSettings {
        title: String::from("View 3D"),
        max_size: Some((1280, 720)),
        ..Default::default()
    })?;

    let Scene {
        members,
        mut camera,
        mut controls,
    } = Scene::build_from(&window, &result)?;

    window.render_loop(move |mut frame_input| {
        controls
            .orbit_control
            .handle_events(&mut camera, &mut frame_input.events);

        controls
            .fly_control
            .handle_events(&mut camera, &mut frame_input.events);

        frame_input
            .screen()
            .clear(ClearState::color_and_depth(0.95, 0.95, 0.95, 1.0, 1.0))
            .render(&camera, &members.containers, &[])
            .render(&camera, &members.packages, &[])
            .render(&camera, &members.labels, &[]);

        FrameOutput::default()
    });

    Ok(())
}

fn cube_mesh(
    length: f32,
    width: f32,
    height: f32,
    x: f32,
    y: f32,
    z: f32,
) -> Result<CpuMesh, Box<dyn Error>> {
    let mut mesh = CpuMesh::cube();
    mesh.transform(
        Mat4::from_translation(vec3(x, y, z))
            * Mat4::from_nonuniform_scale(length / 2.0, width / 2.0, height / 2.0),
    )?;
    Ok(mesh)
}

fn transparent_material(color: Srgba) -> ColorMaterial {
    ColorMaterial {
        color,
        is_transparent: true,
        render_states: RenderStates {
            write_mask: WriteMask::COLOR,
            blend: Blend::TRANSPARENCY,
            ..Default::default()
        },
        ..Default::default()
    }
}

struct SceneControls {
    pub orbit_control: OrbitControl,
    pub fly_control: FlyControl,
}

struct SceneMembers {
    pub containers: Vec<Gm<Mesh, ColorMaterial>>,
    pub packages: Vec<Gm<Mesh, ColorMaterial>>,
    pub labels: Vec<Gm<Mesh, ColorMaterial>>,
}

struct Scene {
    pub members: SceneMembers,
    pub camera: Camera,
    pub controls: SceneControls,
}

struct PartialScene {
    pub members: SceneMembers,
    pub context: Context,
    pub height: f32,
    pub center: f32,
    offset: f32,
}

impl Scene {
    pub fn build_from(window: &Window, result: &PackingResult) -> Result<Self, Box<dyn Error>> {
        const BOX_SPACING: f32 = 15.0;

        let mut scene = PartialScene {
            members: SceneMembers {
                containers: Vec::new(),
                packages: Vec::new(),
                labels: Vec::new(),
            },
            context: window.gl(),
            center: 0.0,
            offset: 0.0,
            height: result
                .parcels
                .iter()
                .map(|parcel| parcel.height())
                .fold(1.0, f32::max),
        };

        let text_generator = TextGenerator::new(include_bytes!("arial.ttf"), 0, 3.0)?;

        for (index, parcel) in result.parcels.iter().enumerate() {
            scene.add_container(&text_generator, &parcel.container, index)?;

            for package in &parcel.packages {
                scene.add_package(&text_generator, package, false)?;
            }

            for package in &result.unallocated {
                scene.add_package(&text_generator, package, true)?;
            }

            scene.offset += parcel.container.bounding_box.length() + BOX_SPACING;
        }

        scene.center = scene.offset / 2.0;

        Ok(Self {
            camera: Camera::new_perspective(
                window.viewport(),
                vec3(scene.offset * 0.75, scene.height * 1.4, scene.height * 1.5),
                vec3(scene.center, 0.0, scene.height * 0.5),
                vec3(0.0, 0.0, 1.0),
                degrees(45.0),
                0.1,
                1000.0,
            ),
            controls: SceneControls {
                orbit_control: OrbitControl::new(
                    vec3(scene.center, 0.0, scene.height * 0.5),
                    1.0,
                    1000.0,
                ),
                fly_control: FlyControl::new(1.0),
            },
            members: scene.members,
        })
    }
}

impl PartialScene {
    fn add_label(
        &mut self,
        text_generator: &TextGenerator,
        text: &str,
        x: f32,
        y: f32,
        z: f32,
        scale: f32,
    ) -> Result<(), Box<dyn Error>> {
        let mut mesh = text_generator.generate(text, TextLayoutOptions::default());
        mesh.transform(Mat4::from_translation(vec3(x, y, z)) * Mat4::from_scale(scale))?;
        self.members.labels.push(Gm::new(
            Mesh::new(&self.context, &mesh),
            ColorMaterial {
                color: Srgba::BLACK,
                ..Default::default()
            },
        ));
        Ok(())
    }

    fn add_container(
        &mut self,
        text_generator: &TextGenerator,
        container: &ReadonlyContainer,
        index: usize,
    ) -> Result<(), Box<dyn Error>> {
        let bbox = &container.bounding_box;
        let mesh = cube_mesh(
            bbox.length(),
            bbox.width(),
            bbox.height(),
            self.offset + (bbox.length() / 2.0),
            bbox.width() / 2.0,
            bbox.height() / 2.0,
        )?;

        self.members.containers.push(Gm::new(
            Mesh::new(&self.context, &mesh),
            transparent_material(Srgba::new(150, 150, 150, 38)),
        ));

        self.add_label(
            &text_generator,
            &format!("#{} - {}", index + 1, container.id),
            self.offset + bbox.length() / 2.0,
            bbox.width() / 2.0,
            bbox.height() + 0.5,
            bbox.width() * 0.05,
        )?;

        Ok(())
    }

    fn add_package(
        &mut self,
        text_generator: &TextGenerator,
        package: &Package,
        loose: bool,
    ) -> Result<(), Box<dyn Error>> {
        let bbox = &package.bounding_box;

        let color = if loose {
            Srgba::new(255, 105, 180, 128)
        } else if package.is_fragile {
            Srgba::new(220, 30, 30, 128)
        } else {
            Srgba::new(30, 90, 220, 128)
        };

        let mesh = cube_mesh(
            bbox.length(),
            bbox.width(),
            bbox.height(),
            self.offset + (bbox.x() + bbox.length() / 2.0),
            bbox.y() + bbox.width() / 2.0,
            bbox.z() + bbox.height() / 2.0,
        )?;

        self.members.packages.push(Gm::new(
            Mesh::new(&self.context, &mesh),
            transparent_material(color),
        ));

        self.add_label(
            text_generator,
            &package.sku,
            self.offset + bbox.x() + bbox.length() / 2.0,
            bbox.y() + bbox.width() / 2.0,
            bbox.z() + bbox.height() + 0.5,
            bbox.width() * 0.05,
        )?;

        Ok(())
    }
}
