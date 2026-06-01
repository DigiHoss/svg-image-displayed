use std::f64::consts::PI;
use svg::{
    self, Cercle, Point, Rectangle, commencer_image_svg, commmencer_grp_svg, terminer_grp_svg,
    terminer_image_svg,
};
const LARGEUR: f64 = 800.;
const LONGUEUR: f64 = 600.;

fn neige() {
    // commencer a ecrire un fichier svg
    commencer_image_svg(LARGEUR, LONGUEUR);
    // commencer le premier groupe qui est un rectangle noir qui represente la bg
    commmencer_grp_svg(0, 0, 0);
    Rectangle::new(LARGEUR, LONGUEUR, Point::new(0., 0.)).tracer();
    terminer_grp_svg();
    for (intensite, rayon) in [(30, 1.), (70, 3.), (130, 4.), (255, 5.)] {
        commmencer_grp_svg(intensite, intensite, intensite);
        let nb_points = (LARGEUR / rayon * LONGUEUR / rayon) as u32 / 30;
        for _ in 0..nb_points {
            let x_rand: f64 = rand::random();
            let y_rand: f64 = rand::random();
            Cercle::new(Point::new(x_rand * LARGEUR, y_rand * LONGUEUR), rayon).tracer();
        }

        terminer_grp_svg();
    }
    terminer_image_svg();
}

// ce trajet circulaire doit etre dynamique, cela veut qu'on doit jouer avec le rayon , OK
pub fn trajet_circulaire(rayon: f64) -> Cercle {
    let mut trajet = Cercle {
        centre: Point { x: 0., y: 0. },
        rayon,
    };

    trajet.centrer(LARGEUR, LONGUEUR);
    trajet
}
fn contour_circulaire(rayon: f64) {
    for angle in 1..360 {
        let angle_rad = angle as f64 * PI / 180.;
        let rayon_spirale = (angle as f64) / 2.;
        let mut cercle_iterer = Cercle {
            centre: trajet_circulaire(rayon_spirale).polaire(angle_rad),
            rayon,
        };
        cercle_iterer.centrer(LARGEUR, LONGUEUR);
        cercle_iterer.tracer();
    }
}
fn spirale() {
    commencer_image_svg(LARGEUR, LONGUEUR);
    commmencer_grp_svg(255, 255, 255);
    Rectangle::new(LARGEUR, LONGUEUR, Point::new(0., 0.)).tracer();
    terminer_grp_svg();
    commmencer_grp_svg(255, 128, 128);
    contour_circulaire(25.);
    terminer_grp_svg();
    commmencer_grp_svg(255, 0, 0);
    contour_circulaire(10.);
    terminer_grp_svg();
    terminer_image_svg();
}

fn main() {
    // neige();
    spirale();
}
