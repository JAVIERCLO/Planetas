use nalgebra_glm::{Vec3, normalize, cross};
use minifb::{Key, Window, WindowOptions};
use std::time::Duration;
use std::f32::consts::PI;

mod framebuffer;
mod ray_intersect;
mod sphere;
mod color;
mod camera;
mod shader;
mod ring;

use framebuffer::Framebuffer;
use ray_intersect::{RayIntersect, Intersect};
use sphere::Sphere;
use ring::Ring;
use color::Color;
use camera::Camera;
use shader::ShaderType;


// Encuentra la intersección más cercana con esferas
fn nearest_sphere_hit(ray_o: &Vec3, ray_d: &Vec3, objects: &[Sphere]) -> Option<(Intersect, usize)> {
    let mut nearest: Option<(Intersect, usize)> = None;
    let mut min_t = f32::INFINITY;
    
    for (idx, obj) in objects.iter().enumerate() {
        let isect = obj.ray_intersect(ray_o, ray_d);
        if isect.is_intersecting && isect.distance < min_t && isect.distance > 1e-3 {
            min_t = isect.distance;
            nearest = Some((isect, idx));
        }
    }
    
    nearest
}
// Encuentra todas las intersecciones con anillos (pueden ser múltiples con alpha)
fn intersect_rings(ray_o: &Vec3, ray_d: &Vec3, rings: &[Ring]) -> Vec<(Intersect, usize)> {
    let mut hits = Vec::new();
    
    for (idx, ring) in rings.iter().enumerate() {
        let isect = ring.ray_intersect(ray_o, ray_d);
        if isect.is_intersecting {
            hits.push((isect, idx));
        }
    }
    
    // Ordenar por distancia (más cercano primero)
    hits.sort_by(|a, b| a.0.distance.partial_cmp(&b.0.distance).unwrap());
    
    hits
}
// Genera la dirección del rayo primario desde la cámara
fn primary_ray_dir(
    x: usize, 
    y: usize, 
    w: usize, 
    h: usize, 
    fov: f32, 
    cam_eye: &Vec3, 
    cam_center: &Vec3, 
    cam_up: &Vec3
) -> Vec3 {
    let forward = normalize(&(cam_center - cam_eye));
    let right = normalize(&cross(&forward, cam_up));
    let up = cross(&right, &forward);

    let aspect = w as f32 / h as f32;
    let px = (2.0 * ((x as f32 + 0.5) / w as f32) - 1.0) * (fov * 0.5).tan() * aspect;
    let py = (1.0 - 2.0 * ((y as f32 + 0.5) / h as f32)) * (fov * 0.5).tan();

    normalize(&(forward + right * px + up * py))
}

// Renderiza la escena con shaders y anillos con transparencia
fn render_with_shaders(
    ray_o: Vec3,
    ray_d: Vec3,
    spheres: &[Sphere],
    rings: &[Ring],
    time: f32,
) -> Color {
    // Encontrar intersección con esferas
    let sphere_hit = nearest_sphere_hit(&ray_o, &ray_d, spheres);
    
    // Encontrar intersecciones con anillos
    let ring_hits = intersect_rings(&ray_o, &ray_d, rings);
    
    // Color base (fondo espacial)
    let mut final_color = Color::new(5, 5, 15);
    
    // Si hay intersección con esfera
    if let Some((hit, idx)) = sphere_hit {
        let sphere_color = spheres[idx].shade(&hit.point, &hit.normal, hit.distance, time);
        
        // Ver si hay anillos más cercanos que la esfera
        let mut rings_in_front = false;
        for (ring_hit, ring_idx) in &ring_hits {
            if ring_hit.distance < hit.distance {
                rings_in_front = true;
                break;
            }
        }
        
        if !rings_in_front {
            final_color = sphere_color;
        }
    }
    
    for (ring_hit, ring_idx) in ring_hits.iter().rev() {
        let to_hit = ring_hit.point - rings[*ring_idx].center;
        let distance_from_center = to_hit.magnitude();
        
        let (ring_color, alpha) = rings[*ring_idx].shade(&ring_hit.point, distance_from_center);
        
        // Alpha blending: color_final = color_ring * alpha + color_fondo * (1 - alpha)
        final_color = ring_color * alpha + final_color * (1.0 - alpha);
    }
    
    final_color
}

fn main() {
    let width: usize = 800;
    let height: usize = 600;

    let mut fb = Framebuffer::new(width, height);
    fb.set_background_color(0x00000000);

    let mut window = Window::new(
        "Sistema Solar",
        width,
        height,
        WindowOptions::default(),
    ).unwrap();


    let mut camera = Camera::new(
        Vec3::new(0.0, 2.0, -9.0),
        Vec3::new(0.0, 0.0, 0.0),  
        Vec3::new(0.0, 1.0, 0.0),   
    );
    let fov = PI / 3.0;
    let rotation_speed = PI / 50.0;

    let spheres = vec![
        // Sol
        Sphere {
            center: Vec3::new(-6.0, 0.0, 0.0),
            radius: 0.6,
            shader_type: ShaderType::Sun,
        },
        // Planeta Rocoso tipo Tierra
        Sphere {
            center: Vec3::new(-3.5, 0.0, 0.0),
            radius: 0.45,
            shader_type: ShaderType::RockyPlanet,
        },
        // Luna de la Tierra
        Sphere {
            center: Vec3::new(-2.8, 0.3, 0.0),
            radius: 0.12,
            shader_type: ShaderType::Moon,
        },
        // Planeta de Lava
        Sphere {
            center: Vec3::new(-1.5, 0.0, 0.0),
            radius: 0.35,
            shader_type: ShaderType::LavaPlanet,
        },
        // Planeta Desértico
        Sphere {
            center: Vec3::new(0.5, 0.0, 0.0),
            radius: 0.4,
            shader_type: ShaderType::DesertPlanet,
        },
        // Gigante Gaseoso tipo Júpiter
        Sphere {
            center: Vec3::new(3.0, 0.0, 0.0),
            radius: 0.8,
            shader_type: ShaderType::GasGiant,
        },
        // Planeta Helado
        Sphere {
            center: Vec3::new(5.5, 0.0, 0.0),
            radius: 0.5,
            shader_type: ShaderType::IcePlanet,
        },
    ];
    
    // Anillos para el gigante gaseoso
    let rings = vec![
        Ring::saturn(Vec3::new(3.0, 0.0, 0.0), 0.8)
    ];
    

    let frame_delay = Duration::from_millis(16);
    let mut time = 0.0f32;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Controles de órbita con flechas
        if window.is_key_down(Key::Left) {
            camera.orbit(rotation_speed, 0.0);
        }
        if window.is_key_down(Key::Right) {
            camera.orbit(-rotation_speed, 0.0);
        }
        if window.is_key_down(Key::Up) {
            camera.orbit(0.0, -rotation_speed);
        }
        if window.is_key_down(Key::Down) {
            camera.orbit(0.0, rotation_speed);
        }

        // Incrementar tiempo para animaciones
        time += 0.016;

        // Renderizar cada pixel
        fb.clear();
        for y in 0..height {
            for x in 0..width {
                let dir = primary_ray_dir(
                    x, y, 
                    width, height, 
                    fov, 
                    &camera.eye, 
                    &camera.center, 
                    &camera.up
                );
                let color = render_with_shaders(camera.eye, dir, &spheres, &rings, time);
                fb.set_current_color(color.to_hex());
                fb.point(x, y);
            }
        }

        window.update_with_buffer(&fb.buffer, width, height).unwrap();
        std::thread::sleep(frame_delay);
    }
}