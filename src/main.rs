use slint::Model;

slint::include_modules!();

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
fn main() -> Result<(), slint::PlatformError> {
    let main_window = MainWindow::new()?;

    let mut tiles: Vec<TileData> = main_window.get_memory_tiles().iter().collect();

    tiles.extend(tiles.clone());

    use rand::seq::SliceRandom;
    let mut rng = rand::thread_rng();
    tiles.shuffle(&mut rng);

    let tiles_model = std::rc::Rc::new(slint::VecModel::from(tiles));
    main_window.set_memory_tiles(tiles_model.clone().into());

    let main_window_weak = main_window.as_weak();
    main_window.on_check_if_pair_solved(move || {
        let mut flipped = tiles_model
            .iter()
            .enumerate()
            .filter(|(_, t)| t.image_visible && !t.solved);

        if let (Some((idx1, mut t1)), Some((idx2, mut t2))) = (flipped.next(), flipped.next()) {
            let is_solved = t1 == t2;
            if is_solved {
                t1.solved = true;
                tiles_model.set_row_data(idx1, t1);
                t2.solved = true;
                tiles_model.set_row_data(idx2, t2);
            } else {
                let main_window = main_window_weak.unwrap();
                main_window.set_disable_tiles(true);
                let tiles_model = tiles_model.clone();
                slint::Timer::single_shot(std::time::Duration::from_secs(1), move || {
                    main_window.set_disable_tiles(false);
                    t1.image_visible = false;
                    tiles_model.set_row_data(idx1, t1);
                    t2.image_visible = false;
                    tiles_model.set_row_data(idx2, t2);
                });
            }
        }
    });

    main_window.run()
}
