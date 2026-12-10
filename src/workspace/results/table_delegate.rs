use std::ops::Range;

use crate::services::{QueryResult, ResultCell};
use gpui::*;
use gpui_kit::component::{
    ActiveTheme as _,
    label::Label,
    table::{Column, TableDelegate, TableState},
};

pub struct EnhancedResultsTableDelegate {
    columns: Vec<Column>,
    // Store the full ResultCell data with metadata
    rows: Vec<Vec<ResultCell>>,
    loading: bool,
    visible_rows: Range<usize>,
}

impl EnhancedResultsTableDelegate {
    pub fn new() -> Self {
        Self {
            rows: vec![],
            columns: vec![],
            loading: false,
            visible_rows: Range::default(),
        }
    }

    pub fn update(&mut self, result: QueryResult) {
        // Convert ResultRows to Vec<Vec<ResultCell>>
        let rows: Vec<Vec<ResultCell>> = result
            .rows
            .clone()
            .iter()
            .map(|row| row.cells.clone())
            .collect();

        // Create columns from metadata
        let columns: Vec<Column> = result
            .columns
            .clone()
            .iter()
            .map(|col_meta| {
                Column::new(&col_meta.name, &col_meta.name).sortable() // Enable sorting for all columns
            })
            .collect();

        self.rows = rows;
        self.columns = columns;
    }
}

impl TableDelegate for EnhancedResultsTableDelegate {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        self.columns[col_ix].clone()
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let col = self.column(col_ix, cx);
        div().child(format!("{}", col.clone().name))
        // let col_meta = if !self.rows.is_empty() && col_ix < self.rows[0].len() {
        //     Some(&self.rows[0][col_ix].column_metadata)
        // } else {
        //     None
        // };

        // let mut th = div();

        // if let Some(meta) = col_meta {
        //     // Show column name and type
        //     th = th.child(
        //         v_flex()
        //             .gap_1()
        //             .child(
        //                 Label::new(&meta.name)
        //                     .text_sm()
        //                     .text_color(cx.theme().foreground),
        //             )
        //             .child(
        //                 Label::new(&meta.type_name)
        //                     .text_xs()
        //                     .text_color(cx.theme().muted_foreground),
        //             ),
        //     );
        // } else {
        //     th = th.child(format!("{}", col.name));
        // }

        // th
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> gpui::Stateful<gpui::Div> {
        div().id(row_ix).on_click(move |ev: &ClickEvent, _, cx| {
            tracing::debug!(
                "You have clicked row {} with secondary: {}",
                row_ix,
                ev.modifiers().secondary(cx)
            );
        })
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        // println!("render_td called: row={}, col={}", row_ix, col_ix);
        // Don't clone all rows - access directly instead
        if let Some(row) = self.rows.get(row_ix) {
            if let Some(cell) = row.get(col_ix) {
                // Only clone the specific cell we need for the closure
                let cell_clone = cell.clone();
                // Create a clickable cell that logs metadata on click
                return div()
                    .cursor_pointer()
                    .on_mouse_up(MouseButton::Left, move |_ev, _, _| {
                        // Log all the metadata for this cell
                        tracing::debug!("\n=== CELL METADATA ===");
                        tracing::debug!("Column Name: {}", cell_clone.column_metadata.name);
                        tracing::debug!("Column Type: {}", cell_clone.column_metadata.type_name);
                        tracing::debug!("Column Ordinal: {}", cell_clone.column_metadata.ordinal);
                        tracing::debug!("Table Name: {:?}", cell_clone.column_metadata.table_name);
                        tracing::debug!(
                            "Is Nullable: {:?}",
                            cell_clone.column_metadata.is_nullable
                        );
                        tracing::debug!("Value: {}", cell_clone.value);
                        tracing::debug!("Is NULL: {}", cell_clone.is_null);
                        tracing::debug!("====================\n");
                    })
                    .child(if cell.is_null {
                        // Style NULL values differently
                        Label::new(&cell.value)
                            .text_color(cx.theme().muted_foreground)
                            .italic()
                    } else {
                        Label::new(&cell.value)
                    })
                    .into_any_element();
            }
        }

        "--".into_any_element()
    }

    fn move_column(
        &mut self,
        col_ix: usize,
        to_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) {
        let col = self.columns.remove(col_ix);
        self.columns.insert(to_ix, col);

        // Also move the cells in each row
        for row in &mut self.rows {
            if col_ix < row.len() && to_ix < row.len() {
                let cell = row.remove(col_ix);
                row.insert(to_ix, cell);
            }
        }
    }

    fn loading(&self, _: &App) -> bool {
        self.loading
    }

    fn load_more_threshold(&self) -> usize {
        150
    }

    // fn load_more(&mut self, _: &mut Window, cx: &mut Context<TableState<Self>>) {
    //     self.loading = true;
    //     cx.spawn(async move |view, cx| {
    //         // Simulate network request
    //         Timer::after(Duration::from_secs(1)).await;
    //         cx.update(|cx| {
    //             let _ = view.update(cx, |view, _| {
    //                 view.delegate_mut().loading = false;
    //             });
    //         })
    //     })
    //     .detach();
    // }

    fn visible_rows_changed(
        &mut self,
        visible_range: Range<usize>,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) {
        self.visible_rows = visible_range;
    }
}
