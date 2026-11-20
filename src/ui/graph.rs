//! レーン表示のための処理を行なうGraph描画エンジンモジュール

use crate::git::model::Commit;

#[derive(Debug, Default, Clone)]
pub struct Cell {
    pub is_merge: bool,
    pub is_commit: bool,
    pub commit_hash: Option<String>,
}

impl Cell {
    pub fn has_hash(&self) -> bool {
        self.commit_hash.is_some()
    }

    pub fn new(parent_hash: Option<String>) -> Self {
        let mut cell = Cell::default();
        cell.commit_hash = parent_hash;
        cell
    }

    pub fn set_hash(&mut self, hash: &str) {
        self.commit_hash = Some(hash.to_string());
    }
}

#[derive(Debug, Default)]
pub struct CommitRow {
    pub cells: Vec<Cell>,
}

impl CommitRow {
    pub fn count_hash(&self) -> usize {
        self.cells.iter().filter(|cell| cell.has_hash()).count()
    }

    pub fn is_empty(&self) -> bool {
        self.count_hash() == 0
    }

    /// ハッシュからレーン位置を探す
    pub fn find_position_by_hash(&self, hash: &str) -> usize {
        for (index, cell) in self.cells.iter().enumerate() {
            if let Some(commit_hash) = &cell.commit_hash {
                if commit_hash as &str == hash {
                    return index;
                }
            }
        }
        self.cells.len()
    }

    /// 特定のハッシュのみをNoneに変換する
    pub fn remove_hash(&mut self, hash: &str) {
        for cell in self.cells.iter_mut() {
            if let Some(h) = &cell.commit_hash {
                if h == hash {
                    cell.commit_hash = None
                }
            }
        }
    }

    /// 空白のセルのポジションを取得
    pub fn find_empty_position(&self) -> usize {
        for (index, cell) in self.cells.iter().enumerate() {
            if !cell.has_hash() {
                return index;
            }
        }
        self.cells.len()
    }
}

pub enum GraphGlyph {
    Vertical,
}

#[derive(Debug)]
pub struct CommitView {
    pub commit: Commit,
    pub glyphs: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Graph {
    pub prev_row: CommitRow,
    pub current_row: CommitRow,
    pub next_row: CommitRow,
    pub lane_pos: usize,
    pub parents: Vec<String>,
}

impl Graph {
    /// グラフ描画に必要なデータセットを作成する
    pub fn create_glyphs(&mut self, commit: &Commit) -> Vec<String> {
        let cells = self.generate_cells(commit);
        let glyphs: Vec<String> = cells.iter().map(|cell| self.cell_to_glyph(cell)).collect();
        glyphs
    }

    /// セルの生成
    fn generate_cells(&mut self, commit: &Commit) -> Vec<Cell> {
        self.regist_commit(commit);
        self.update_cell_state();
        let cells = self.current_row.cells.clone();
        self.advance_row();
        self.reduce_lane();
        cells
    }

    /// コミットを登録
    fn regist_commit(&mut self, commit: &Commit) {
        self.lane_pos = self.current_row.find_position_by_hash(&commit.hash);
        self.regist_parent(commit);
    }

    /// 親コミットを登録
    fn regist_parent(&mut self, commit: &Commit) {
        let parents = &commit.parents;
        self.parents = parents.to_vec();
        self.expand_lane();
        self.next_row.remove_hash(&commit.hash);
        for parent in parents {
            // next_rowにある登録予定のコミットのハッシュがあるセルを空にし親コミットを登録
            let empty_pos: usize = self.next_row.find_empty_position();
            if empty_pos < self.next_row.cells.len() {
                self.next_row.cells[empty_pos].set_hash(parent);
            } else {
                // 末尾に追加する場合は他の行も併せて拡張
                self.next_row
                    .cells
                    .push(Cell::new(Some(parent.to_string())));
                self.prev_row.cells.push(Cell::new(None));
                self.current_row.cells.push(Cell::new(None));
            }
        }
    }

    /// レーン数の拡張
    fn expand_lane(&mut self) {
        while self.lane_pos + self.parents.len() > self.current_row.cells.len() {
            self.prev_row.cells.push(Cell::new(None));
            self.current_row.cells.push(Cell::new(None));
            self.next_row.cells.push(Cell::new(None));
        }
    }

    /// レーン数の削減
    fn reduce_lane(&mut self) {
        let row = &mut self.current_row;
        let lane_size = row.cells.len();
        if let Some(last) = row.cells.last() {
            if !last.has_hash() && lane_size > 1 {
                row.cells.pop();
                self.prev_row.cells.pop();
                self.next_row.cells.pop();
            }
        }
    }

    /// セルの状態更新
    fn update_cell_state(&mut self) {
        for (index, cell) in self.current_row.cells.iter_mut().enumerate() {
            cell.is_commit = self.lane_pos == index;
            cell.is_merge = self.parents.len() > 1;
        }
    }

    ///  セルをグリフに変換
    fn cell_to_glyph(&self, cell: &Cell) -> String {
        if cell.is_merge && cell.is_commit {
            return " M".to_string();
        }
        if cell.is_commit {
            return " O".to_string();
        }
        "[]".to_string()
    }

    /// 行の世代交代を行なう
    fn advance_row(&mut self) {
        for (i, ((prev, current), next)) in self
            .prev_row
            .cells
            .iter_mut()
            .zip(self.current_row.cells.iter_mut())
            .zip(self.next_row.cells.iter())
            .enumerate()
        {
            *prev = current.clone();
            if (i == self.lane_pos && self.parents.len() > 0) || !prev.has_hash() {
                *prev = next.clone();
            }
            *current = next.clone();
        }
    }
}
