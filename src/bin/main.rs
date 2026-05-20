use svg::{self, Cercle, Point, Rectangle};

const LARGEUR: f64 = 800.;
const LONGUEUR: f64 = 600.;

fn neige() {
    // commencer a ecrire un fichier svg
    svg::commencer_image_svg(LARGEUR, LONGUEUR);
    // commencer le premier groupe qui est un rectangle noir qui represente la bg
    svg::commmencer_grp_svg(0, 0, 0);
    Rectangle::new(LARGEUR, LONGUEUR, Point::new(0., 0.)).tracer();
    svg::terminer_grp_svg();
    for (intensite, rayon) in [(30, 1.), (70, 3.), (130, 4.), (255, 5.)] {
        svg::commmencer_grp_svg(intensite, intensite, intensite);
        let nb_points = (LARGEUR / rayon * LONGUEUR / rayon) as u32 / 30;
        for _ in 0..nb_points {
            let x_rand: f64 = rand::random();
            let y_rand: f64 = rand::random();
            Cercle::new(Point::new(x_rand * LARGEUR, y_rand * LONGUEUR), rayon).tracer();
        }

        svg::terminer_grp_svg();
    }
    svg::terminer_image_svg();
}

fn main() {
    neige();
}
