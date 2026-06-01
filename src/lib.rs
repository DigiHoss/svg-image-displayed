pub struct Point {
    pub x: f64,
    pub y: f64,
}

pub struct Rectangle {
    largeur: f64,
    longueur: f64,
    point: Point,
}

pub struct Cercle {
    pub centre: Point,
    pub rayon: f64,
}
impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    pub fn centre(largeur: f64, longueur: f64) -> Self {
        Self {
            x: largeur / 2.,
            y: longueur / 2.,
        }
    }
}

impl Rectangle {
    pub fn new(largeur: f64, longueur: f64, point_depart: Point) -> Self {
        Self {
            largeur,
            longueur,
            point: point_depart,
        }
    }

    pub fn tracer(&self) {
        println!(
            "<rect x='{}' y='{}' width='{}' height='{}' />",
            self.point.x, self.point.y, self.largeur, self.longueur
        );
    }
}

impl Cercle {
    pub fn new(centre: Point, rayon: f64) -> Self {
        Self { centre, rayon }
    }

    pub fn polaire(&self, angle: f64) -> Point {
        let x = self.rayon * angle.cos(); // x = rho * cos(theta)
        let y = self.rayon * angle.sin(); // y = rho * sin(theta)
        Point { x, y }
    }

    pub fn centrer(&mut self, largeur: f64, longueur: f64) {
        self.centre.x += largeur / 2.;
        self.centre.y += longueur / 2.;
    }

    pub fn tracer(&self) {
        println!(
            "<circle cx='{}' cy='{}' r='{}' />",
            self.centre.x, self.centre.y, self.rayon
        );
    }
}

pub fn commencer_image_svg(largeur: f64, longueur: f64) {
    println!("<svg width='{}' height='{}'>", largeur, longueur);
}

pub fn commmencer_grp_svg(rouge: u8, blue: u8, vert: u8) {
    println!("<g fill='rgb({}, {}, {})'>", rouge, blue, vert);
}

pub fn terminer_grp_svg() {
    println!("</g>");
}

pub fn terminer_image_svg() {
    println!("</svg>");
}
