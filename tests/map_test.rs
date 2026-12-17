use rand::SeedableRng;
use rand::rngs::StdRng;
use sts_tui::game::map::Map;

#[test]
fn map_pathing() {
    let mut rng = StdRng::seed_from_u64(42);
    let mut map = Map::new(&mut rng);
    println!("floor0 available count = {}", map.current_options().len());
    let node = map.choose(&mut rng);
    println!("chose {:?}, next available count = {}", node, map.current_options().len());
    println!("available indices = {:?}", map.available);
    assert!(map.current_options().len() <= 4);
}