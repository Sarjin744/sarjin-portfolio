use std::cell::RefCell;
use std::fmt::Write;
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, Event, HtmlElement, Window};

use crate::animation::{QualityTier, ViewportClass};
use crate::input::ListenerGuard;
use crate::renderer::RendererInfo;

/// Centralized, single-source-of-truth portfolio data model.
/// Edit values here to update all UI sections across the application.
pub struct PortfolioData {
    pub profile: ProfileInfo,
    pub skills: Vec<SkillEntry>,
    pub projects: Vec<ProjectEntry>,
    pub education: EducationEntry,
    pub contacts: Vec<ContactEntry>,
}

pub struct ProfileInfo {
    pub name: &'static str,
    pub positioning: &'static str,
    pub hero_eyebrow: &'static str,
    pub intro: &'static str,
    pub github_url: &'static str,
    pub about_summary: &'static str,
    pub about_focus: &'static str,
    pub about_pillars: [&'static str; 3],
}

pub struct SkillEntry {
    pub name: &'static str,
    pub domain: &'static str,
    pub detail: &'static str,
}

/// Centralized project record.
/// Fields marked `// EDITABLE:` can be updated directly when repository metadata is absent.
pub struct ProjectEntry {
    pub title: &'static str,
    pub category: &'static str,
    pub filter_group: &'static str,
    pub short_description: &'static str,
    pub problem_solved: &'static str,
    pub technologies: &'static [&'static str],
    pub github_url: &'static str,
    pub live_demo_url: Option<&'static str>,
    pub deployment_info: Option<&'static str>,
}

pub struct EducationEntry {
    pub degree: &'static str,
    pub field_note: &'static str,
    pub highlights: &'static [&'static str],
}

#[derive(Clone, Copy)]
pub enum ContactKind {
    GitHub,
    LinkedIn,
    Email,
}

pub struct ContactEntry {
    pub kind: ContactKind,
    pub label: &'static str,
    pub value: &'static str,
    pub href: &'static str,
    pub external: bool,
}

impl PortfolioData {
    /// Returns the centralized portfolio content for SARJIN C, populated from verified
    /// `Sarjin744` GitHub repositories with clearly marked editable placeholders for absent fields.
    pub fn load() -> Self {
        Self {
            profile: ProfileInfo {
                name: "SARJIN C",
                positioning: "AI-Assisted Software Developer | Application Developer",
                hero_eyebrow: "AI-ASSISTED SOFTWARE DEVELOPER",
                intro: "I build modern applications and software products using AI-powered development workflows. I combine problem-solving, modern technologies and AI coding agents to turn ideas into functional, deployable applications.",
                github_url: "https://github.com/Sarjin744",
                about_summary: "I build applications, software products and web applications using modern development technologies and AI coding agents to accelerate development, problem-solving and implementation.",
                about_focus: "I work across the full application lifecycle—using AI coding agents to speed up coding, debugging, and iteration while focusing on problem-solving, clean product structure, and reliable deployment.",
                about_pillars: [
                    "AI-Accelerated Development & Debugging",
                    "Practical Web, Full Stack & Mobile Apps",
                    "Automated Builds, Containers & Deployment",
                ],
            },
            skills: vec![
                SkillEntry {
                    name: "AI-Assisted Development",
                    domain: "Workflow",
                    detail: "Using AI-powered workflows to accelerate architecture exploration, implementation, debugging, and iteration.",
                },
                SkillEntry {
                    name: "AI Coding Agents",
                    domain: "Automation",
                    detail: "Directing coding agents to scaffold features, troubleshoot bugs, refactor modules, and speed up delivery.",
                },
                SkillEntry {
                    name: "Application Development",
                    domain: "Engineering",
                    detail: "Turning product ideas into functional, deployable desktop, mobile, and browser-based applications.",
                },
                SkillEntry {
                    name: "Full Stack Development",
                    domain: "Engineering",
                    detail: "Building Express and FastAPI backend services connected to responsive web frontends and REST APIs.",
                },
                SkillEntry {
                    name: "Web Development",
                    domain: "Frontend",
                    detail: "Creating responsive single-page interfaces, interactive components, and browser-ready web experiences.",
                },
                SkillEntry {
                    name: "Software Development",
                    domain: "Core",
                    detail: "Structured problem-solving, debugging, modular code organization, and practical feature implementation.",
                },
                SkillEntry {
                    name: "DevOps & Deployment",
                    domain: "Infrastructure",
                    detail: "Packaging and shipping apps with Docker, Kubernetes, Terraform, Ansible, NGINX, and GitHub Actions.",
                },
                SkillEntry {
                    name: "Git & GitHub",
                    domain: "Version Control",
                    detail: "Repository management, branching, automated workflows, and deploying web apps directly from GitHub.",
                },
                SkillEntry {
                    name: "Linux",
                    domain: "Systems",
                    detail: "Shell scripting, container runtime configuration, local server tooling, and environment troubleshooting.",
                },
                SkillEntry {
                    name: "MongoDB",
                    domain: "Database",
                    detail: "Schema modeling and CRUD persistence with Mongoose for user accounts, records, and application data.",
                },
                SkillEntry {
                    name: "HTML, CSS and JavaScript",
                    domain: "Web Core",
                    detail: "Semantic markup, responsive layouts, custom styling, and client-side API integration.",
                },
                SkillEntry {
                    name: "Rust and WebAssembly",
                    domain: "Portfolio Stack",
                    detail: "Implemented in this portfolio using Rust compiled to WebAssembly alongside a WebGPU rendering pipeline.",
                },
            ],
            projects: vec![
                ProjectEntry {
                    title: "Suspicious Website Detector",
                    category: "Full Stack • Web Application",
                    filter_group: "Full Stack",
                    // NOTE: Repo had no README/description; summarized strictly from backend/frontend source files.
                    // EDITABLE: Refine short_description & problem_solved if additional features are added.
                    short_description: "Full-stack web application with an Express/MongoDB backend and React user and admin dashboards for checking submitted URLs.",
                    problem_solved: "Evaluates submitted websites with domain inspection and risk-scoring helpers while managing user accounts, saved analysis history, and admin views.",
                    technologies: &["JavaScript", "React", "Node.js", "Express", "MongoDB", "JWT", "Render"],
                    github_url: "https://github.com/Sarjin744/suspicious-website-detector",
                    // EDITABLE: Set Some("https://...") once the Render static site URL is confirmed live.
                    live_demo_url: None,
                    deployment_info: Some("Render Blueprint (render.yaml): Node web service + React static site"),
                },
                ProjectEntry {
                    title: "BrainSpark Internship Project",
                    category: "Mobile • Android Application",
                    filter_group: "Mobile",
                    short_description: "Animated Android mobile quiz application built with Java and Android Studio featuring real-time scoring and Material UI.",
                    problem_solved: "Gives students and interview-prep learners an interactive MCQ practice flow with ProgressBar tracking, BottomSheetDialog result summaries, and quick quiz restarts.",
                    technologies: &["Java", "Android Studio", "Gradle", "Material UI", "XML Layouts"],
                    github_url: "https://github.com/Sarjin744/BrainSpark_Internship_project",
                    // EDITABLE: Add APK release or Play Store link when published.
                    live_demo_url: None,
                    deployment_info: Some("Android Gradle build (APK target via Android Studio)"),
                },
                ProjectEntry {
                    title: "FanTrack DevOps",
                    category: "Backend API • DevOps",
                    filter_group: "DevOps",
                    // NOTE: README.MD in repo was empty; summarized strictly from app/ and IaC/CI files.
                    // EDITABLE: Expand short_description & problem_solved with your project summary.
                    short_description: "FastAPI and FastF1 telemetry service backed by an automated multi-tool DevOps delivery and provisioning stack.",
                    problem_solved: "Automates testing, container builds, local/cluster orchestration, and infrastructure provisioning for a Formula 1 telemetry API.",
                    technologies: &["Python", "FastAPI", "FastF1", "Docker", "Kubernetes", "Terraform", "Ansible", "GitHub Actions"],
                    github_url: "https://github.com/Sarjin744/fantrack-devops",
                    // EDITABLE: Add deployed endpoint URL if hosted publicly.
                    live_demo_url: None,
                    deployment_info: Some("Docker Compose, Kubernetes (k8s/), Terraform (Docker provider), Ansible & GitHub Actions CI/CD"),
                },
                ProjectEntry {
                    title: "Hospital Appointment DevOps",
                    category: "Web App • DevOps",
                    filter_group: "DevOps",
                    // NOTE: Repo had no README; summarized strictly from index.html, Dockerfile, deploy.sh, and workflow.
                    // EDITABLE: Update live_demo_url if GitHub Pages is active on your account.
                    short_description: "Lightweight Hospital Appointment Booking web application packaged in an NGINX container with automated GitHub Pages delivery.",
                    problem_solved: "Simplifies client-side appointment booking while automating reproducible NGINX container runs and static CI/CD publishing on push to main.",
                    technologies: &["HTML", "CSS", "JavaScript", "Docker", "NGINX", "Shell", "GitHub Actions"],
                    github_url: "https://github.com/Sarjin744/hospital-appointment-devops",
                    // EDITABLE: Set Some("https://sarjin744.github.io/hospital-appointment-devops/") if Pages is enabled.
                    live_demo_url: None,
                    deployment_info: Some("Docker (nginx:alpine on port 8080:80 via deploy.sh) & GitHub Actions → GitHub Pages"),
                },
                ProjectEntry {
                    title: "Quantum Secure Banking",
                    category: "Microservices • Backend • DevOps",
                    filter_group: "Full Stack",
                    short_description: "Cloud-native microservices banking application with NGINX routing, fraud-check rules, Merkle-tree audit logs, and simulated post-quantum signatures.",
                    problem_solved: "Coordinates multi-service transaction workflows using FastAPI microservices, Consul service discovery, automated Kubernetes scaling, and CI/CD deployment.",
                    technologies: &["Python", "FastAPI", "NGINX", "Consul", "Docker", "Kubernetes", "Terraform", "Prometheus"],
                    github_url: "https://github.com/Sarjin744/quantum-secure-banking",
                    // EDITABLE: Add live cluster URL if exposed publicly.
                    live_demo_url: None,
                    deployment_info: Some("Docker Compose, Kubernetes (HPA + Ingress), Terraform, GitHub Actions CI/CD & Prometheus"),
                },
            ],
            education: EducationEntry {
                degree: "B.Tech Computer Science and Engineering",
                field_note: "Core academic foundations in software engineering, systems architecture, databases, computer networks, and web application development.",
                highlights: &[
                    "Software Engineering & Application Design",
                    "Operating Systems, Linux & Computer Networks",
                    "Database Management & Cloud Deployment",
                ],
            },
            contacts: vec![
                ContactEntry {
                    kind: ContactKind::GitHub,
                    label: "GitHub",
                    value: "github.com/Sarjin744",
                    href: "https://github.com/Sarjin744",
                    external: true,
                },
                ContactEntry {
                    kind: ContactKind::LinkedIn,
                    label: "LinkedIn",
                    value: "linkedin.com/in/c-sarjin-",
                    href: "https://linkedin.com/in/c-sarjin-",
                    external: true,
                },
                ContactEntry {
                    kind: ContactKind::Email,
                    label: "Email",
                    value: "csarjin7@gmail.com",
                    href: "mailto:csarjin7@gmail.com",
                    external: false,
                },
            ],
        }
    }
}

struct SectionCache {
    el: Element,
    doc_top: f32,
    revealed: bool,
}

struct MagneticButton {
    html_el: HtmlElement,
    doc_cx: f32,
    doc_cy: f32,
    cur_x: f32,
    cur_y: f32,
    dirty: bool,
}

struct DepthCard {
    html_el: HtmlElement,
    doc_cx: f32,
    doc_cy: f32,
    half_w: f32,
    half_h: f32,
    cur_rx: f32,
    cur_ry: f32,
    dirty: bool,
}

#[derive(Default)]
struct UiActions {
    selected_filter: Option<&'static str>,
    filter_dirty: bool,
    open_project_idx: Option<usize>,
    modal_dirty: bool,
    nav_open: bool,
    nav_dirty: bool,
}

struct DebugHud {
    fps_el: Element,
    frame_el: Element,
    renderer_el: Element,
    webgpu_el: Element,
    dpr_el: Element,
}

/// Coordinates UI rendering, interactive project filtering/inspection,
/// gated debug HUD telemetry, and zero-layout-thrashing OS-grade interactions.
pub struct PortfolioShell {
    data: PortfolioData,
    root_el: Option<Element>,
    header_el: Option<Element>,
    nav_toggle_el: Option<Element>,
    debug_hud: Option<DebugHud>,
    modal_el: Option<Element>,
    nav_links: Vec<Element>,
    filter_buttons: Vec<(Element, &'static str)>,
    project_cards: Vec<(Element, &'static str)>,
    sections: Vec<SectionCache>,
    buttons: Vec<MagneticButton>,
    cards: Vec<DepthCard>,
    has_dirty_targets: bool,
    actions: Rc<RefCell<UiActions>>,
    _guards: Vec<ListenerGuard>,
    active_nav_idx: Option<usize>,
    doc_scroll_height: f32,
    last_scroll_y: f32,
    last_reduced_motion: Option<bool>,
    last_tier: Option<QualityTier>,
    last_viewport: Option<ViewportClass>,
    last_particle_count: usize,
    last_touch: Option<bool>,
    scratch: String,
}

impl PortfolioShell {
    /// Mounts initial sections from `PortfolioData`; debug HUD & modal are omitted/lazy in production.
    pub fn mount(doc: &Document, window: &Window, data: PortfolioData, debug_enabled: bool) -> Self {
        let actions = Rc::new(RefCell::new(UiActions {
            selected_filter: Some("All"),
            filter_dirty: false,
            open_project_idx: None,
            modal_dirty: false,
            nav_open: false,
            nav_dirty: false,
        }));
        let mut guards: Vec<ListenerGuard> = Vec::with_capacity(16);
        let (nav_links, nav_toggle_el) = mount_header(doc, &data.profile, &actions, &mut guards);

        let (filter_buttons, project_cards) = {
            let root_el = doc.get_element_by_id("portfolio-root");
            let mut f_btns = Vec::new();
            let mut p_cards = Vec::new();

            if let Some(root) = &root_el {
                clear_children(root);
                let _ = root.append_child(&build_hero_section(doc, &data.profile));
                let _ = root.append_child(&build_about_section(doc, &data.profile));
                let _ = root.append_child(&build_skills_section(doc, &data.skills));

                let (proj_sec, fb, pc) =
                    build_projects_section(doc, &data.projects, &actions, &mut guards);
                f_btns = fb;
                p_cards = pc;
                let _ = root.append_child(&proj_sec);

                let _ = root.append_child(&build_education_section(doc, &data.education));
                let _ = root.append_child(&build_contact_section(doc, &data.contacts));
                let _ = root.append_child(&build_footer(doc, &data.profile));

                let _ = root.set_attribute("data-ready", "true");
            }
            (f_btns, p_cards)
        };

        if let Some(old_modal) = doc.get_element_by_id("project-modal") {
            old_modal.remove();
        }
        if let Some(old_dbg) = doc.get_element_by_id("perf-debug-hud") {
            old_dbg.remove();
        }
        let debug_hud = if debug_enabled {
            Some(mount_debug_hud(doc))
        } else {
            None
        };

        // Escape key closes modal or mobile navigation drawer cleanly
        {
            let act_ref = Rc::clone(&actions);
            let cb = Closure::<dyn FnMut(Event)>::new(move |ev: Event| {
                if let Ok(val) = js_sys::Reflect::get(ev.as_ref(), &JsValue::from_str("key")) {
                    if val.as_string().as_deref() == Some("Escape") {
                        let mut a = act_ref.borrow_mut();
                        if a.open_project_idx.is_some() {
                            a.open_project_idx = None;
                            a.modal_dirty = true;
                        }
                        if a.nav_open {
                            a.nav_open = false;
                            a.nav_dirty = true;
                        }
                    }
                }
            });
            if let Ok(guard) = ListenerGuard::attach(window.as_ref(), "keydown", cb) {
                guards.push(guard);
            }
        }

        let mut shell = Self {
            data,
            root_el: doc.get_element_by_id("portfolio-root"),
            header_el: doc.get_element_by_id("site-header"),
            nav_toggle_el,
            debug_hud,
            modal_el: None,
            nav_links,
            filter_buttons,
            project_cards,
            sections: Vec::with_capacity(6),
            buttons: Vec::with_capacity(4),
            cards: Vec::with_capacity(20),
            has_dirty_targets: false,
            actions,
            _guards: guards,
            active_nav_idx: None,
            doc_scroll_height: 0.0,
            last_scroll_y: -1.0,
            last_reduced_motion: None,
            last_tier: None,
            last_viewport: None,
            last_particle_count: 0,
            last_touch: None,
            scratch: String::with_capacity(96),
        };

        shell.refresh_layout_cache(doc, window);
        shell
    }

    /// Re-reads bounding rects ONLY on mount, resize, or project filter updates (never every frame).
    pub fn refresh_layout_cache(&mut self, doc: &Document, window: &Window) {
        let scroll_y = window.scroll_y().unwrap_or(0.0) as f32;
        self.doc_scroll_height = doc
            .document_element()
            .map(|e| e.scroll_height() as f32)
            .unwrap_or(0.0);

        self.sections.clear();
        for id in ["hero", "about", "skills", "projects", "education", "contact"] {
            if let Some(el) = doc.get_element_by_id(id) {
                let rect = el.get_bounding_client_rect();
                let revealed =
                    el.get_attribute("data-revealed").as_deref() == Some("true") || id == "hero";
                if revealed {
                    let _ = el.set_attribute("data-revealed", "true");
                }
                self.sections.push(SectionCache {
                    el,
                    doc_top: rect.top() as f32 + scroll_y,
                    revealed,
                });
            }
        }

        self.buttons.clear();
        if let Ok(nodes) = doc.query_selector_all(".btn") {
            for i in 0..nodes.length() {
                if let Some(node) = nodes.item(i) {
                    if let Ok(html_el) = node.dyn_into::<HtmlElement>() {
                        let rect = html_el.get_bounding_client_rect();
                        self.buttons.push(MagneticButton {
                            html_el,
                            doc_cx: (rect.left() + rect.width() * 0.5) as f32,
                            doc_cy: (rect.top() + rect.height() * 0.5) as f32 + scroll_y,
                            cur_x: 0.0,
                            cur_y: 0.0,
                            dirty: false,
                        });
                    }
                }
            }
        }

        self.cards.clear();
        if let Ok(nodes) = doc.query_selector_all(".project-card, .skill-card, .contact-card") {
            for i in 0..nodes.length() {
                if let Some(node) = nodes.item(i) {
                    if let Ok(html_el) = node.dyn_into::<HtmlElement>() {
                        if html_el.get_attribute("hidden").is_some() {
                            continue;
                        }
                        let rect = html_el.get_bounding_client_rect();
                        if rect.width() <= 0.0 || rect.height() <= 0.0 {
                            continue;
                        }
                        self.cards.push(DepthCard {
                            html_el,
                            doc_cx: (rect.left() + rect.width() * 0.5) as f32,
                            doc_cy: (rect.top() + rect.height() * 0.5) as f32 + scroll_y,
                            half_w: (rect.width() * 0.5).max(1.0) as f32,
                            half_h: (rect.height() * 0.5).max(1.0) as f32,
                            cur_rx: 0.0,
                            cur_ry: 0.0,
                            dirty: false,
                        });
                    }
                }
            }
        }

        self.last_scroll_y = -1.0;
    }

    /// Syncs `data-motion`, `data-tier`, `data-viewport`, `data-particles`, and `data-touch`
    /// attributes only when values change.
    pub fn sync_environment(
        &mut self,
        doc: &Document,
        tier: QualityTier,
        viewport: ViewportClass,
        particle_count: usize,
        reduced_motion: bool,
        is_touch: bool,
    ) {
        if self.last_reduced_motion != Some(reduced_motion) {
            self.last_reduced_motion = Some(reduced_motion);
            if let Some(html) = doc.document_element() {
                let _ = html.set_attribute(
                    "data-motion",
                    if reduced_motion { "reduced" } else { "full" },
                );
            }
            if reduced_motion {
                for sec in &mut self.sections {
                    if !sec.revealed {
                        sec.revealed = true;
                        let _ = sec.el.set_attribute("data-revealed", "true");
                    }
                }
                self.reset_active_transforms();
            }
        }

        if self.last_tier != Some(tier) {
            self.last_tier = Some(tier);
            if let Some(root) = &self.root_el {
                let _ = root.set_attribute("data-tier", tier.label());
            }
            if tier == QualityTier::Eco {
                self.reset_active_transforms();
            }
        }

        if self.last_viewport != Some(viewport) {
            self.last_viewport = Some(viewport);
            if let Some(root) = &self.root_el {
                let _ = root.set_attribute("data-viewport", viewport.label());
            }
        }

        if self.last_particle_count != particle_count {
            self.last_particle_count = particle_count;
            if let Some(root) = &self.root_el {
                self.scratch.clear();
                let _ = write!(self.scratch, "{particle_count}");
                let _ = root.set_attribute("data-particles", &self.scratch);
            }
        }

        if self.last_touch != Some(is_touch) {
            self.last_touch = Some(is_touch);
            if let Some(root) = &self.root_el {
                let _ = root.set_attribute("data-touch", if is_touch { "true" } else { "false" });
            }
            if is_touch {
                self.reset_active_transforms();
            }
        }
    }

    /// Processes any queued filter/modal UI actions, then updates scroll reveals,
    /// active navigation, magnetic buttons, and 3D card depth.
    pub fn step_interactions(
        &mut self,
        doc: &Document,
        window: &Window,
        dt: f32,
        scroll_y: f32,
        css_height: f32,
        client_x: f32,
        client_y: f32,
        pointer_active: bool,
        tier: QualityTier,
        reduced_motion: bool,
    ) {
        self.process_ui_actions(doc, window);

        // 1. Section reveal + active section tracking (only when scroll_y changed)
        if (scroll_y - self.last_scroll_y).abs() > 0.5 {
            self.last_scroll_y = scroll_y;
            let reveal_line = scroll_y + css_height * 0.90;
            let focus_line = scroll_y + css_height * 0.36;
            let mut active_sec = 0usize;

            for (idx, sec) in self.sections.iter_mut().enumerate() {
                if !sec.revealed && sec.doc_top <= reveal_line {
                    sec.revealed = true;
                    let _ = sec.el.set_attribute("data-revealed", "true");
                }
                if sec.doc_top <= focus_line {
                    active_sec = idx;
                }
            }

            if self.doc_scroll_height > 0.0 && scroll_y + css_height >= self.doc_scroll_height - 24.0
            {
                active_sec = self.sections.len().saturating_sub(1);
            }

            let nav_idx = active_sec.checked_sub(1);
            if nav_idx != self.active_nav_idx {
                if let Some(prev) = self.active_nav_idx {
                    if let Some(el) = self.nav_links.get(prev) {
                        let _ = el.set_attribute("data-active", "false");
                    }
                }
                if let Some(next) = nav_idx {
                    if let Some(el) = self.nav_links.get(next) {
                        let _ = el.set_attribute("data-active", "true");
                    }
                }
                self.active_nav_idx = nav_idx;
            }
        }

        if reduced_motion || tier == QualityTier::Eco || (!pointer_active && !self.has_dirty_targets)
        {
            return;
        }

        let lerp_t = 1.0 - (-16.0 * dt).exp();
        let mut any_dirty = false;

        // 2. Magnetic CTA buttons
        for btn in &mut self.buttons {
            let vp_cy = btn.doc_cy - scroll_y;
            let dx = client_x - btn.doc_cx;
            let dy = client_y - vp_cy;
            let dist_sq = dx * dx + dy * dy;

            let (target_x, target_y) = if pointer_active && dist_sq < 84.0 * 84.0 {
                let falloff = 1.0 - (dist_sq.sqrt() / 84.0);
                (
                    (dx * 0.14 * falloff).clamp(-6.0, 6.0),
                    (dy * 0.14 * falloff).clamp(-5.0, 5.0),
                )
            } else {
                (0.0, 0.0)
            };

            let near_zero = target_x == 0.0
                && target_y == 0.0
                && btn.cur_x.abs() < 0.08
                && btn.cur_y.abs() < 0.08;

            if near_zero {
                if btn.dirty {
                    btn.cur_x = 0.0;
                    btn.cur_y = 0.0;
                    btn.dirty = false;
                    let _ = btn.html_el.style().remove_property("transform");
                }
            } else {
                btn.cur_x += (target_x - btn.cur_x) * lerp_t;
                btn.cur_y += (target_y - btn.cur_y) * lerp_t;
                btn.dirty = true;
                any_dirty = true;
                self.scratch.clear();
                let _ = write!(
                    self.scratch,
                    "translate3d({:.2}px, {:.2}px, 0)",
                    btn.cur_x, btn.cur_y
                );
                let _ = btn.html_el.style().set_property("transform", &self.scratch);
            }
        }

        // 3. Subtle 3D perspective & hover lighting on hovered card only
        let tilt_scale = if tier == QualityTier::High { 3.2 } else { 1.8 };
        for card in &mut self.cards {
            let vp_cy = card.doc_cy - scroll_y;
            let dx = client_x - card.doc_cx;
            let dy = client_y - vp_cy;
            let inside = pointer_active && dx.abs() <= card.half_w && dy.abs() <= card.half_h;

            let (target_rx, target_ry) = if inside {
                let nx = (dx / card.half_w).clamp(-1.0, 1.0);
                let ny = (dy / card.half_h).clamp(-1.0, 1.0);
                (-ny * tilt_scale, nx * tilt_scale)
            } else {
                (0.0, 0.0)
            };

            let settled = !inside && card.cur_rx.abs() < 0.04 && card.cur_ry.abs() < 0.04;
            if settled {
                if card.dirty {
                    card.cur_rx = 0.0;
                    card.cur_ry = 0.0;
                    card.dirty = false;
                    let style = card.html_el.style();
                    let _ = style.remove_property("transform");
                    let _ = style.remove_property("--spot-opacity");
                    let _ = style.remove_property("--mx");
                    let _ = style.remove_property("--my");
                }
            } else {
                card.cur_rx += (target_rx - card.cur_rx) * lerp_t;
                card.cur_ry += (target_ry - card.cur_ry) * lerp_t;
                card.dirty = true;
                any_dirty = true;

                let style = card.html_el.style();
                if inside {
                    let pct_x = ((dx / card.half_w) * 0.5 + 0.5) * 100.0;
                    let pct_y = ((dy / card.half_h) * 0.5 + 0.5) * 100.0;
                    self.scratch.clear();
                    let _ = write!(self.scratch, "{pct_x:.1}%");
                    let _ = style.set_property("--mx", &self.scratch);
                    self.scratch.clear();
                    let _ = write!(self.scratch, "{pct_y:.1}%");
                    let _ = style.set_property("--my", &self.scratch);
                    let _ = style.set_property("--spot-opacity", "1");
                } else {
                    let _ = style.set_property("--spot-opacity", "0");
                }

                self.scratch.clear();
                let lift_z = if inside { 6.0 } else { 0.0 };
                let lift_y = if inside { -2.5 } else { 0.0 };
                let _ = write!(
                    self.scratch,
                    "perspective(920px) rotateX({:.2}deg) rotateY({:.2}deg) translate3d(0, {lift_y:.2}px, {lift_z:.2}px)",
                    card.cur_rx, card.cur_ry
                );
                let _ = style.set_property("transform", &self.scratch);
            }
        }
        self.has_dirty_targets = any_dirty;
    }

    /// Returns true if a UI action (filter, modal, or mobile nav toggle) is queued.
    pub fn has_pending_actions(&self) -> bool {
        let a = self.actions.borrow();
        a.filter_dirty || a.modal_dirty || a.nav_dirty
    }

    fn process_ui_actions(&mut self, doc: &Document, window: &Window) {
        let (filter_update, modal_update, nav_update) = {
            let mut a = self.actions.borrow_mut();
            let f = if a.filter_dirty {
                a.filter_dirty = false;
                a.selected_filter
            } else {
                None
            };
            let m = if a.modal_dirty {
                a.modal_dirty = false;
                Some(a.open_project_idx)
            } else {
                None
            };
            let n = if a.nav_dirty {
                a.nav_dirty = false;
                Some(a.nav_open)
            } else {
                None
            };
            (f, m, n)
        };

        if let Some(open) = nav_update {
            let val = if open { "true" } else { "false" };
            if let Some(header) = &self.header_el {
                let _ = header.set_attribute("data-nav-open", val);
            }
            if let Some(toggle) = &self.nav_toggle_el {
                let _ = toggle.set_attribute("aria-expanded", val);
            }
        }

        if let Some(selected) = filter_update {
            self.reset_active_transforms();
            for (btn, group) in &self.filter_buttons {
                let active = *group == selected;
                let _ = btn.set_attribute("data-selected", if active { "true" } else { "false" });
            }
            for (card_el, group) in &self.project_cards {
                if selected == "All" || *group == selected {
                    let _ = card_el.remove_attribute("hidden");
                } else {
                    let _ = card_el.set_attribute("hidden", "true");
                }
            }
            self.refresh_layout_cache(doc, window);
        }

        if let Some(idx_opt) = modal_update {
            match idx_opt.and_then(|i| self.data.projects.get(i)) {
                Some(project) => {
                    // Lazy-mount modal DOM only when first requested
                    if self.modal_el.is_none() {
                        let m = build_project_modal(doc, &self.actions, &mut self._guards);
                        if let Some(body) = doc.body() {
                            let _ = body.append_child(&m);
                        }
                        self.modal_el = Some(m);
                    }
                    if let Some(modal) = &self.modal_el {
                        populate_project_modal(doc, modal, project);
                        let _ = modal.remove_attribute("hidden");
                        let _ = modal.set_attribute("data-open", "true");
                    }
                }
                None => {
                    if let Some(modal) = &self.modal_el {
                        let _ = modal.set_attribute("data-open", "false");
                        let _ = modal.set_attribute("hidden", "true");
                    }
                }
            }
        }
    }

    fn reset_active_transforms(&mut self) {
        self.has_dirty_targets = false;
        for btn in &mut self.buttons {
            if btn.dirty {
                btn.cur_x = 0.0;
                btn.cur_y = 0.0;
                btn.dirty = false;
                let _ = btn.html_el.style().remove_property("transform");
            }
        }
        for card in &mut self.cards {
            if card.dirty {
                card.cur_rx = 0.0;
                card.cur_ry = 0.0;
                card.dirty = false;
                let style = card.html_el.style();
                let _ = style.remove_property("transform");
                let _ = style.remove_property("--spot-opacity");
                let _ = style.remove_property("--mx");
                let _ = style.remove_property("--my");
            }
        }
    }

    /// Updates debug HUD renderer/WebGPU/DPR metadata (no-op in production mode).
    pub fn set_debug_renderer_info(
        &mut self,
        info: &RendererInfo,
        tier: QualityTier,
        dpr: f32,
        width: u32,
        height: u32,
    ) {
        let Some(hud) = &self.debug_hud else {
            return;
        };
        self.scratch.clear();
        let _ = write!(
            self.scratch,
            "Renderer: {} ({}) [{}]",
            info.backend_kind,
            info.adapter_name,
            tier.label()
        );
        hud.renderer_el.set_text_content(Some(&self.scratch));

        hud.webgpu_el.set_text_content(Some(if info.webgpu_available {
            "WebGPU: Available"
        } else {
            "WebGPU: Unavailable"
        }));

        self.set_debug_dpr(dpr, width, height);
    }

    /// Updates debug HUD DPR & physical resolution readout (no-op in production mode).
    pub fn set_debug_dpr(&mut self, dpr: f32, width: u32, height: u32) {
        let Some(hud) = &self.debug_hud else {
            return;
        };
        self.scratch.clear();
        let _ = write!(self.scratch, "DPR: {dpr:.2}x ({width}×{height})");
        hud.dpr_el.set_text_content(Some(&self.scratch));
    }

    /// Updates debug HUD FPS & frame-time readouts using zero heap allocations (no-op in production).
    pub fn update_debug_metrics(&mut self, fps: f32, avg_ms: f32, max_ms: f32) {
        let Some(hud) = &self.debug_hud else {
            return;
        };
        self.scratch.clear();
        let _ = write!(self.scratch, "FPS: {fps:.0}");
        hud.fps_el.set_text_content(Some(&self.scratch));

        self.scratch.clear();
        let _ = write!(self.scratch, "Frame: {avg_ms:.1} ms avg / {max_ms:.1} ms max");
        hud.frame_el.set_text_content(Some(&self.scratch));
    }
}

fn mount_debug_hud(doc: &Document) -> DebugHud {
    let hud = create_el(doc, "aside", "perf-debug-hud");
    hud.set_id("perf-debug-hud");
    let _ = hud.set_attribute("role", "status");
    let _ = hud.set_attribute("aria-label", "Performance debug metrics");

    let title = create_text_el(doc, "div", "dbg-title", "PERF DEBUG");
    let fps_el = create_text_el(doc, "div", "dbg-row", "FPS: --");
    fps_el.set_id("dbg-fps");
    let frame_el = create_text_el(doc, "div", "dbg-row", "Frame: -- ms");
    frame_el.set_id("dbg-frame");
    let renderer_el = create_text_el(doc, "div", "dbg-row", "Renderer: Initializing...");
    renderer_el.set_id("dbg-renderer");
    let webgpu_el = create_text_el(doc, "div", "dbg-row", "WebGPU: Checking...");
    webgpu_el.set_id("dbg-webgpu");
    let dpr_el = create_text_el(doc, "div", "dbg-row", "DPR: --");
    dpr_el.set_id("dbg-dpr");

    let _ = hud.append_child(&title);
    let _ = hud.append_child(&fps_el);
    let _ = hud.append_child(&frame_el);
    let _ = hud.append_child(&renderer_el);
    let _ = hud.append_child(&webgpu_el);
    let _ = hud.append_child(&dpr_el);

    if let Some(body) = doc.body() {
        let _ = body.append_child(&hud);
    }

    DebugHud {
        fps_el,
        frame_el,
        renderer_el,
        webgpu_el,
        dpr_el,
    }
}

fn mount_header(
    doc: &Document,
    profile: &ProfileInfo,
    actions: &Rc<RefCell<UiActions>>,
    guards: &mut Vec<ListenerGuard>,
) -> (Vec<Element>, Option<Element>) {
    let mut nav_els = Vec::with_capacity(5);
    let Some(header) = doc.get_element_by_id("site-header") else {
        return (nav_els, None);
    };
    clear_children(&header);
    let _ = header.set_attribute("data-nav-open", "false");

    let nav_wrap = create_el(doc, "div", "nav-inner");

    let brand = create_link(doc, "brand-mark", "#hero", false);
    brand.set_text_content(Some(profile.name));
    {
        let act_ref = Rc::clone(actions);
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
            let mut a = act_ref.borrow_mut();
            if a.nav_open {
                a.nav_open = false;
                a.nav_dirty = true;
            }
        });
        if let Ok(guard) = ListenerGuard::attach(brand.as_ref(), "click", cb) {
            guards.push(guard);
        }
    }
    let _ = nav_wrap.append_child(&brand);

    let toggle = create_text_el(doc, "button", "nav-toggle", "☰");
    let _ = toggle.set_attribute("type", "button");
    let _ = toggle.set_attribute("aria-label", "Toggle navigation menu");
    let _ = toggle.set_attribute("aria-expanded", "false");
    let _ = toggle.set_attribute("aria-controls", "primary-nav");
    {
        let act_ref = Rc::clone(actions);
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
            let mut a = act_ref.borrow_mut();
            a.nav_open = !a.nav_open;
            a.nav_dirty = true;
        });
        if let Ok(guard) = ListenerGuard::attach(toggle.as_ref(), "click", cb) {
            guards.push(guard);
        }
    }

    let nav = create_el(doc, "nav", "nav-links");
    nav.set_id("primary-nav");
    let _ = nav.set_attribute("aria-label", "Primary navigation");
    for (label, href) in [
        ("About", "#about"),
        ("Skills", "#skills"),
        ("Projects", "#projects"),
        ("Education", "#education"),
        ("Contact", "#contact"),
    ] {
        let link = create_link(doc, "nav-link", href, false);
        link.set_text_content(Some(label));
        let act_ref = Rc::clone(actions);
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
            let mut a = act_ref.borrow_mut();
            if a.nav_open {
                a.nav_open = false;
                a.nav_dirty = true;
            }
        });
        if let Ok(guard) = ListenerGuard::attach(link.as_ref(), "click", cb) {
            guards.push(guard);
        }
        let _ = nav.append_child(&link);
        nav_els.push(link);
    }

    let _ = nav_wrap.append_child(&nav);
    let _ = nav_wrap.append_child(&toggle);
    let _ = header.append_child(&nav_wrap);
    (nav_els, Some(toggle))
}

fn build_hero_section(doc: &Document, profile: &ProfileInfo) -> Element {
    let section = create_el(doc, "section", "section hero-section");
    section.set_id("hero");
    let _ = section.set_attribute("data-reveal", "true");
    let _ = section.set_attribute("data-revealed", "true");

    let card = create_el(doc, "div", "glass-panel hero-panel");

    let eyebrow = create_text_el(doc, "p", "eyebrow", profile.hero_eyebrow);
    let title = create_text_el(doc, "h1", "hero-title", profile.name);
    let positioning = create_text_el(doc, "p", "hero-positioning", profile.positioning);
    let intro = create_text_el(doc, "p", "hero-intro", profile.intro);

    let actions = create_el(doc, "div", "hero-actions");

    let btn_projects = create_link(doc, "btn btn-primary", "#projects", false);
    btn_projects.set_text_content(Some("View Projects"));

    let btn_github = create_link(doc, "btn btn-glass", profile.github_url, true);
    btn_github.set_text_content(Some("GitHub"));

    let btn_contact = create_link(doc, "btn btn-glass", "#contact", false);
    btn_contact.set_text_content(Some("Contact"));

    let _ = actions.append_child(&btn_projects);
    let _ = actions.append_child(&btn_github);
    let _ = actions.append_child(&btn_contact);

    let _ = card.append_child(&eyebrow);
    let _ = card.append_child(&title);
    let _ = card.append_child(&positioning);
    let _ = card.append_child(&intro);
    let _ = card.append_child(&actions);

    let _ = section.append_child(&card);
    section
}

fn build_about_section(doc: &Document, profile: &ProfileInfo) -> Element {
    let section = create_el(doc, "section", "section about-section");
    section.set_id("about");
    let _ = section.set_attribute("data-reveal", "true");

    let _ = section.append_child(&create_section_header(doc, "01 // PROFILE", "About"));

    let card = create_el(doc, "div", "glass-panel about-panel");
    let grid = create_el(doc, "div", "about-grid");

    let narrative = create_el(doc, "div", "about-narrative");
    let _ = narrative.append_child(&create_text_el(doc, "p", "about-lead", profile.about_summary));
    let _ = narrative.append_child(&create_text_el(doc, "p", "about-body", profile.about_focus));

    let pillars = create_el(doc, "ul", "about-pillars");
    for item in profile.about_pillars {
        let li = create_text_el(doc, "li", "pillar-item", item);
        let _ = pillars.append_child(&li);
    }

    let _ = grid.append_child(&narrative);
    let _ = grid.append_child(&pillars);
    let _ = card.append_child(&grid);
    let _ = section.append_child(&card);

    section
}

fn build_skills_section(doc: &Document, skills: &[SkillEntry]) -> Element {
    let section = create_el(doc, "section", "section skills-section");
    section.set_id("skills");
    let _ = section.set_attribute("data-reveal", "true");

    let _ = section.append_child(&create_section_header(doc, "02 // CAPABILITIES", "Skills"));

    let grid = create_el(doc, "div", "skills-grid");
    for skill in skills {
        let card = create_el(doc, "article", "glass-panel skill-card");
        let _ = card.append_child(&create_text_el(doc, "span", "skill-domain", skill.domain));
        let _ = card.append_child(&create_text_el(doc, "h3", "skill-name", skill.name));
        let _ = card.append_child(&create_text_el(doc, "p", "skill-detail", skill.detail));
        let _ = grid.append_child(&card);
    }

    let _ = section.append_child(&grid);
    section
}

fn build_projects_section(
    doc: &Document,
    projects: &[ProjectEntry],
    actions: &Rc<RefCell<UiActions>>,
    guards: &mut Vec<ListenerGuard>,
) -> (Element, Vec<(Element, &'static str)>, Vec<(Element, &'static str)>) {
    let section = create_el(doc, "section", "section projects-section");
    section.set_id("projects");
    let _ = section.set_attribute("data-reveal", "true");

    let head_row = create_el(doc, "div", "projects-head-row");
    let _ = head_row.append_child(&create_section_header(doc, "03 // SELECTED APPLICATIONS", "Projects"));

    let filter_bar = create_el(doc, "div", "filter-bar");
    let _ = filter_bar.set_attribute("role", "group");
    let _ = filter_bar.set_attribute("aria-label", "Filter projects by domain");

    let mut filter_buttons = Vec::new();
    for group in ["All", "Full Stack", "Mobile", "DevOps"] {
        let btn = create_text_el(doc, "button", "filter-pill", group);
        let _ = btn.set_attribute("type", "button");
        let _ = btn.set_attribute("data-selected", if group == "All" { "true" } else { "false" });

        let act_ref = Rc::clone(actions);
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
            let mut a = act_ref.borrow_mut();
            a.selected_filter = Some(group);
            a.filter_dirty = true;
        });
        if let Ok(guard) = ListenerGuard::attach(btn.as_ref(), "click", cb) {
            guards.push(guard);
        }

        let _ = filter_bar.append_child(&btn);
        filter_buttons.push((btn, group));
    }
    let _ = head_row.append_child(&filter_bar);
    let _ = section.append_child(&head_row);

    let grid = create_el(doc, "div", "projects-grid");
    let mut project_cards = Vec::with_capacity(projects.len());

    for (idx, project) in projects.iter().enumerate() {
        let card = create_el(doc, "article", "glass-panel project-card");

        let top = create_el(doc, "div", "project-top");
        let _ = top.append_child(&create_text_el(doc, "span", "project-category", project.category));
        let _ = top.append_child(&create_text_el(doc, "h3", "project-name", project.title));
        let _ = top.append_child(&create_text_el(doc, "p", "project-desc", project.short_description));

        let meta_box = create_el(doc, "div", "project-meta-box");
        let prob = create_el(doc, "p", "project-meta-line");
        let _ = prob.append_child(&create_text_el(doc, "span", "meta-key", "Problem Solved: "));
        let _ = prob.append_child(&create_text_el(doc, "span", "meta-val", project.problem_solved));
        let _ = meta_box.append_child(&prob);

        if let Some(deploy) = project.deployment_info {
            let dep = create_el(doc, "p", "project-meta-line");
            let _ = dep.append_child(&create_text_el(doc, "span", "meta-key", "Deployment: "));
            let _ = dep.append_child(&create_text_el(doc, "span", "meta-val", deploy));
            let _ = meta_box.append_child(&dep);
        }

        let tags = create_el(doc, "ul", "tag-list");
        for tech in project.technologies {
            let _ = tags.append_child(&create_text_el(doc, "li", "tech-tag", tech));
        }

        let links = create_el(doc, "div", "project-links");
        let gh = create_link(doc, "card-link", project.github_url, true);
        gh.set_text_content(Some("GitHub ↗"));
        let _ = links.append_child(&gh);

        if let Some(demo_url) = project.live_demo_url {
            let demo = create_link(doc, "card-link card-link-accent", demo_url, true);
            demo.set_text_content(Some("Live Demo ↗"));
            let _ = links.append_child(&demo);
        }

        let inspect = create_text_el(doc, "button", "card-link card-inspect-btn", "Inspect Details");
        let _ = inspect.set_attribute("type", "button");
        let act_ref = Rc::clone(actions);
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
            let mut a = act_ref.borrow_mut();
            a.open_project_idx = Some(idx);
            a.modal_dirty = true;
        });
        if let Ok(guard) = ListenerGuard::attach(inspect.as_ref(), "click", cb) {
            guards.push(guard);
        }
        let _ = links.append_child(&inspect);

        let _ = card.append_child(&top);
        let _ = card.append_child(&meta_box);
        let _ = card.append_child(&tags);
        let _ = card.append_child(&links);
        let _ = grid.append_child(&card);

        project_cards.push((card, project.filter_group));
    }

    let _ = section.append_child(&grid);
    (section, filter_buttons, project_cards)
}

fn build_project_modal(
    doc: &Document,
    actions: &Rc<RefCell<UiActions>>,
    guards: &mut Vec<ListenerGuard>,
) -> Element {
    let backdrop = create_el(doc, "div", "project-modal-backdrop");
    backdrop.set_id("project-modal");
    let _ = backdrop.set_attribute("role", "dialog");
    let _ = backdrop.set_attribute("aria-modal", "true");
    let _ = backdrop.set_attribute("aria-labelledby", "modal-title");
    let _ = backdrop.set_attribute("hidden", "true");

    let dialog = create_el(doc, "div", "glass-panel project-modal-dialog");

    let header = create_el(doc, "div", "modal-header");
    let title_wrap = create_el(doc, "div", "");
    let cat = create_el(doc, "span", "project-category");
    cat.set_id("modal-category");
    let title = create_el(doc, "h3", "modal-title");
    title.set_id("modal-title");
    let _ = title_wrap.append_child(&cat);
    let _ = title_wrap.append_child(&title);

    let close_btn = create_text_el(doc, "button", "card-link modal-close-btn", "Close ✕");
    let _ = close_btn.set_attribute("type", "button");
    let _ = close_btn.set_attribute("aria-label", "Close project details");

    let _ = header.append_child(&title_wrap);
    let _ = header.append_child(&close_btn);

    let desc = create_el(doc, "p", "modal-desc");
    desc.set_id("modal-desc");

    let prob_block = create_el(doc, "div", "modal-info-block");
    let _ = prob_block.append_child(&create_text_el(doc, "span", "modal-label", "PROBLEM SOLVED"));
    let prob_val = create_el(doc, "p", "modal-value");
    prob_val.set_id("modal-problem");
    let _ = prob_block.append_child(&prob_val);

    let deploy_block = create_el(doc, "div", "modal-info-block");
    deploy_block.set_id("modal-deploy-block");
    let _ = deploy_block.append_child(&create_text_el(
        doc,
        "span",
        "modal-label",
        "DEPLOYMENT & INFRASTRUCTURE",
    ));
    let deploy_val = create_el(doc, "p", "modal-value");
    deploy_val.set_id("modal-deploy");
    let _ = deploy_block.append_child(&deploy_val);

    let tags = create_el(doc, "ul", "tag-list");
    tags.set_id("modal-tags");

    let links = create_el(doc, "div", "project-links");
    links.set_id("modal-links");

    let _ = dialog.append_child(&header);
    let _ = dialog.append_child(&desc);
    let _ = dialog.append_child(&prob_block);
    let _ = dialog.append_child(&deploy_block);
    let _ = dialog.append_child(&tags);
    let _ = dialog.append_child(&links);
    let _ = backdrop.append_child(&dialog);

    // Close button listener
    {
        let act_ref = Rc::clone(actions);
        let cb = Closure::<dyn FnMut(Event)>::new(move |_| {
            let mut a = act_ref.borrow_mut();
            a.open_project_idx = None;
            a.modal_dirty = true;
        });
        if let Ok(guard) = ListenerGuard::attach(close_btn.as_ref(), "click", cb) {
            guards.push(guard);
        }
    }

    // Backdrop click-to-close (ignore clicks inside dialog)
    {
        let act_ref = Rc::clone(actions);
        let backdrop_ref = backdrop.clone();
        let cb = Closure::<dyn FnMut(Event)>::new(move |ev: Event| {
            if let Some(target) = ev.target() {
                if target == *backdrop_ref.as_ref() {
                    let mut a = act_ref.borrow_mut();
                    a.open_project_idx = None;
                    a.modal_dirty = true;
                }
            }
        });
        if let Ok(guard) = ListenerGuard::attach(backdrop.as_ref(), "click", cb) {
            guards.push(guard);
        }
    }

    backdrop
}

fn populate_project_modal(doc: &Document, _modal: &Element, project: &ProjectEntry) {
    if let Some(el) = doc.get_element_by_id("modal-category") {
        el.set_text_content(Some(project.category));
    }
    if let Some(el) = doc.get_element_by_id("modal-title") {
        el.set_text_content(Some(project.title));
    }
    if let Some(el) = doc.get_element_by_id("modal-desc") {
        el.set_text_content(Some(project.short_description));
    }
    if let Some(el) = doc.get_element_by_id("modal-problem") {
        el.set_text_content(Some(project.problem_solved));
    }
    if let (Some(block), Some(val)) = (
        doc.get_element_by_id("modal-deploy-block"),
        doc.get_element_by_id("modal-deploy"),
    ) {
        match project.deployment_info {
            Some(deploy) => {
                val.set_text_content(Some(deploy));
                let _ = block.remove_attribute("hidden");
            }
            None => {
                let _ = block.set_attribute("hidden", "true");
            }
        }
    }
    if let Some(tags) = doc.get_element_by_id("modal-tags") {
        clear_children(&tags);
        for tech in project.technologies {
            let _ = tags.append_child(&create_text_el(doc, "li", "tech-tag", tech));
        }
    }
    if let Some(links) = doc.get_element_by_id("modal-links") {
        clear_children(&links);
        let gh = create_link(doc, "card-link", project.github_url, true);
        gh.set_text_content(Some("View on GitHub ↗"));
        let _ = links.append_child(&gh);

        if let Some(demo) = project.live_demo_url {
            let d = create_link(doc, "card-link card-link-accent", demo, true);
            d.set_text_content(Some("Live Demo ↗"));
            let _ = links.append_child(&d);
        } else {
            let note = create_text_el(
                doc,
                "span",
                "modal-demo-note",
                "Live demo URL not published yet",
            );
            let _ = links.append_child(&note);
        }
    }
}

fn build_education_section(doc: &Document, edu: &EducationEntry) -> Element {
    let section = create_el(doc, "section", "section education-section");
    section.set_id("education");
    let _ = section.set_attribute("data-reveal", "true");

    let _ = section.append_child(&create_section_header(doc, "04 // ACADEMICS", "Education"));

    let card = create_el(doc, "div", "glass-panel education-panel");
    let _ = card.append_child(&create_text_el(doc, "span", "edu-label", "UNDERGRADUATE DEGREE"));
    let _ = card.append_child(&create_text_el(doc, "h3", "edu-degree", edu.degree));
    let _ = card.append_child(&create_text_el(doc, "p", "edu-note", edu.field_note));

    let list = create_el(doc, "ul", "tag-list");
    for item in edu.highlights {
        let _ = list.append_child(&create_text_el(doc, "li", "tech-tag", item));
    }
    let _ = card.append_child(&list);
    let _ = section.append_child(&card);

    section
}

fn build_contact_section(doc: &Document, contacts: &[ContactEntry]) -> Element {
    let section = create_el(doc, "section", "section contact-section");
    section.set_id("contact");
    let _ = section.set_attribute("data-reveal", "true");

    let _ = section.append_child(&create_section_header(doc, "05 // CONNECT", "Contact"));

    let grid = create_el(doc, "div", "contact-grid");
    for item in contacts {
        let card = create_link(doc, "glass-panel contact-card", item.href, item.external);
        let head = create_el(doc, "div", "contact-head");
        if let Some(icon) = create_contact_icon(doc, item.kind) {
            let _ = head.append_child(&icon);
        }
        let _ = head.append_child(&create_text_el(doc, "span", "contact-label", item.label));
        let _ = card.append_child(&head);
        let _ = card.append_child(&create_text_el(doc, "span", "contact-value", item.value));
        let _ = grid.append_child(&card);
    }

    let _ = section.append_child(&grid);
    section
}

fn create_contact_icon(doc: &Document, kind: ContactKind) -> Option<Element> {
    const SVG_NS: &str = "http://www.w3.org/2000/svg";
    let path_data = match kind {
        ContactKind::GitHub => {
            "M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0 1 12 6.844a9.59 9.59 0 0 1 2.504.337c1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.02 10.02 0 0 0 22 12.017C22 6.484 17.522 2 12 2Z"
        }
        ContactKind::LinkedIn => {
            "M19 3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14m-.5 15.5v-5.3a3.26 3.26 0 0 0-3.26-3.26c-.85 0-1.84.52-2.28 1.3v-1.11h-2.79v8.37h2.79v-4.93c0-.77.62-1.4 1.39-1.4a1.4 1.4 0 0 1 1.4 1.4v4.93h2.75M6.88 8.56a1.68 1.68 0 0 0 1.68-1.68c0-.93-.75-1.69-1.68-1.69a1.69 1.69 0 0 0-1.69 1.69c0 .93.76 1.68 1.69 1.68m1.39 9.94v-8.37H5.5v8.37h2.77Z"
        }
        ContactKind::Email => {
            "M4 4h16c1.1 0 2 .9 2 2v12c0 1.1-.9 2-2 2H4c-1.1 0-2-.9-2-2V6c0-1.1.9-2 2-2zm16 3.38V6H4v1.38l8 5 8-5zM4 9.74V18h16V9.74l-8 5-8-5z"
        }
    };

    let svg = doc.create_element_ns(Some(SVG_NS), "svg").ok()?;
    let _ = svg.set_attribute("class", "contact-icon");
    let _ = svg.set_attribute("viewBox", "0 0 24 24");
    let _ = svg.set_attribute("width", "18");
    let _ = svg.set_attribute("height", "18");
    let _ = svg.set_attribute("fill", "currentColor");
    let _ = svg.set_attribute("aria-hidden", "true");

    let path = doc.create_element_ns(Some(SVG_NS), "path").ok()?;
    let _ = path.set_attribute("d", path_data);
    let _ = svg.append_child(&path);
    Some(svg)
}

fn build_footer(doc: &Document, profile: &ProfileInfo) -> Element {
    let footer = create_el(doc, "footer", "site-footer");
    let text = format!(
        "{} · {} · Powered by Rust, WebAssembly & WebGPU",
        profile.name, profile.positioning
    );
    footer.set_text_content(Some(&text));
    footer
}

fn create_section_header(doc: &Document, index_label: &str, heading: &str) -> Element {
    let wrap = create_el(doc, "div", "section-header");
    let _ = wrap.append_child(&create_text_el(doc, "span", "section-index", index_label));
    let _ = wrap.append_child(&create_text_el(doc, "h2", "section-title", heading));
    wrap
}

fn clear_children(el: &Element) {
    el.set_text_content(Some(""));
}

fn create_el(doc: &Document, tag: &str, class_name: &str) -> Element {
    let el = doc.create_element(tag).expect("valid HTML tag");
    if !class_name.is_empty() {
        el.set_class_name(class_name);
    }
    el
}

fn create_text_el(doc: &Document, tag: &str, class_name: &str, text: &str) -> Element {
    let el = create_el(doc, tag, class_name);
    el.set_text_content(Some(text));
    el
}

/// Validates outbound and anchor URLs against an explicit safe-scheme allowlist.
/// Blocks `javascript:`, `data:`, `vbscript:`, cleartext `http://`, and control characters.
fn sanitize_href(raw: &str) -> &str {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return "#";
    }
    if trimmed.starts_with('#') {
        return trimmed;
    }
    if let Some(rest) = trimmed.strip_prefix("https://") {
        if !rest.is_empty() && !rest.starts_with('/') {
            return trimmed;
        }
    }
    if let Some(addr) = trimmed.strip_prefix("mailto:") {
        if addr.contains('@') && !addr.starts_with('@') && !addr.ends_with('@') {
            return trimmed;
        }
    }
    "#"
}

fn create_link(doc: &Document, class_name: &str, href: &str, external: bool) -> Element {
    let el = create_el(doc, "a", class_name);
    let safe_href = sanitize_href(href);
    let _ = el.set_attribute("href", safe_href);
    if external && safe_href.starts_with("https://") {
        let _ = el.set_attribute("target", "_blank");
        let _ = el.set_attribute("rel", "noopener noreferrer");
        let _ = el.set_attribute("referrerpolicy", "no-referrer");
    }
    el
}
