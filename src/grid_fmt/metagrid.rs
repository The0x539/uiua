use super::ElemAlign;

// TODO: explore smallvecs here.
// It is extremely common for the outer vec (of both grids and metagrids) to have length 1.
// It is also very common for the innermost vec to be pretty short.

/// A two-dimensional collection of values, usually either [char]s or nested `Grid<char>` values.
///
/// The rows may be jagged during construction or manipulation, but this is typically only an intermediate state:
/// a `Grid` passed between loosely coupled code can usually be expected to be rectangular.
#[repr(transparent)]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Grid<T = char>(pub Vec<Vec<T>>);

/// A grid of grids.
///
/// When formatting an array, each element is formatted as an individual grid.
/// As an intermediate state, these grids are arranged into a `Metagrid`,
/// in order to take care of alignment and gaps/dividers.
pub type Metagrid<T = char> = Grid<Grid<T>>;

impl<T> Grid<T> {
    /// `°△˙⊟0`
    /// Constructs a new empty grid.
    pub fn new() -> Self {
        Self(vec![])
    }
    /// `=₀⧻`
    /// Returns `true` if the grid contains no rows.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// `¤¤`
    /// Constructs a 1x1 grid from one element.
    pub fn from_scalar(val: T) -> Self {
        Self(vec![vec![val]])
    }
    /// `˜↯`
    /// Constructs a `rows`x`cols` grid by cloning one element.
    pub fn from_scalar_shape(val: T, (rows, cols): (usize, usize)) -> Self
    where
        T: Clone,
    {
        Self(vec![vec![val; cols]; rows])
    }
    /// `¤`
    /// Constructs a grid from one row.
    pub fn from_row(row: Vec<T>) -> Self {
        Self(vec![row])
    }
    /// `⧻`
    /// Returns the number of rows in the grid.
    pub fn len_0(&self) -> usize {
        self.0.len()
    }
    /// `⧻₁`
    /// Returns the number of columns in the grid.
    /// A grid with zero rows also has zero columns.
    /// A grid with jagged rows is as wide as its widest row.
    pub fn len_1(&self) -> usize {
        self.0.iter().map(|row| row.len()).max().unwrap_or(0)
    }
    /// Returns a reference to the element at a position, or `None` if out of bounds.
    pub fn cell(&self, i: (usize, usize)) -> Option<&T> {
        self.0.get(i.0)?.get(i.1)
    }
    /// Returns a mutable reference to the element at a position, or `None` if out of bounds.
    pub fn cell_mut(&mut self, i: (usize, usize)) -> Option<&mut T> {
        self.0.get_mut(i.0)?.get_mut(i.1)
    }
    /// Returns a reference to the row at a position, or `None` if out of bounds.
    pub fn row(&self, i0: usize) -> Option<&[T]> {
        self.0.get(i0).map(|r| &**r)
    }
    /// Returns an iterator over the rows of the grid.
    pub fn rows(&self) -> impl Iterator<Item = &[T]> + Clone {
        self.0.iter().map(|r| &**r)
    }
    /// Returns an iterator that allows modifying each row.
    pub fn rows_mut(&mut self) -> impl Iterator<Item = &mut Vec<T>> {
        self.0.iter_mut()
    }
    /// Returns a one-dimensional iterator over all the cells of the grid, in row-major order.
    pub fn cells(&self) -> impl Iterator<Item = &T> + Clone {
        self.0.iter().flatten()
    }
    /// `▽≡◇⊃(>⊙⧻|⬚@.⊡)`
    /// Returns an iterator over the *cells* in one column of the grid.
    /// If the rows are jagged, the iterator will skip rows that are too short to have a value for the column.
    pub fn column(&self, i1: usize) -> impl Iterator<Item = &T> + Clone {
        self.rows().filter_map(move |row| row.get(i1))
    }
    /// `▽≡◇⊃(>⊙⧻|⬚@.⊡)`
    /// Returns an iterator that allows mutating each cell in one column of the grid.
    /// As with [column], short jagged rows will be skipped.
    pub fn column_mut(&mut self, i1: usize) -> impl Iterator<Item = &mut T> {
        self.rows_mut().filter_map(move |row| row.get_mut(i1))
    }
    /// `⟜⊡♭₂⇡⊸△₂`
    /// Returns a 1-dimensional iterator over all the cells of the grid,
    /// in row-major order, accompanied by each cell's two-dimensional index.
    pub fn enumerate_cells(&self) -> impl Iterator<Item = (usize, usize, &T)> + Clone {
        self.0
            .iter()
            .enumerate()
            .flat_map(|(i0, r)| std::iter::repeat(i0).zip(r).enumerate())
            .map(|(i0, (i1, r))| (i0, i1, r))
    }
    /// `⊂`
    /// Concatenates another grid with this one along the first axis,
    /// *i.e.* by concatenating the two outer vectors.
    pub fn append_0(&mut self, rhs: Self) {
        self.0.extend(rhs.0);
    }
    /// `⊂`
    /// Concatenates two grids along the first axis,
    /// *i.e.* by concatenating the two outer vectors.
    pub fn join_0(mut self, rhs: Self) -> Self {
        self.0.extend(rhs.0);
        self
    }
    /// `≡⊂`
    /// Concatenates another grid with this one along the second axis,
    /// *i.e.* by concatenating each pair of inner vectors.
    ///
    /// Panics if the row counts do not match.
    pub fn append_1(&mut self, rhs: Self) {
        assert_eq!(self.0.len(), rhs.0.len());
        for (self_row, rhs_row) in self.0.iter_mut().zip(rhs.0) {
            self_row.extend(rhs_row);
        }
    }
    /// `≡⊂`
    /// Concatenates two grids along the second axis,
    /// *i.e.* by concatenating each pair of inner vectors.
    ///
    /// Panics if the row counts do not match.
    pub fn join_1(mut self, rhs: Self) -> Self {
        assert_eq!(self.0.len(), rhs.0.len());
        for (self_row, rhs_row) in self.0.iter_mut().zip(rhs.0) {
            self_row.extend(rhs_row);
        }
        self
    }
    /// `⊂⌞`
    /// Appends one row to the grid.
    pub fn push(&mut self, new_row: Vec<T>) {
        self.0.push(new_row);
    }
    /// `/×◫≍ ≡◇⧻`
    /// Checks whether all rows have consistent width.
    pub fn is_rectangular(&self) -> bool {
        all_same(self.rows().map(|row| row.len()))
    }
}

impl Grid<char> {
    /// `¤¤`
    /// Constructs a 1x1 grid from one character.
    pub fn from_utf32(row: Vec<char>) -> Self {
        Self::from_row(row)
    }
    /// `¤°utf₈`
    /// Constructs a single-row grid from the characters of a string.
    pub fn from_utf8(s: &str) -> Self {
        Self::from_utf32(s.chars().collect())
    }
    /// `≡°utf₈`
    /// Constructs a grid from a sequence of "row strings".
    pub fn from_utf8_rows(iter: impl IntoIterator<Item: AsRef<str>>) -> Self {
        Self(
            iter.into_iter()
                .map(|row| row.as_ref().chars().collect())
                .collect(),
        )
    }
    /// `/◇$"_\n_" ⍚utf₈`
    /// Constructs a newline-delimited [String] from the rows of this grid.
    pub fn flatten_to_string(&self) -> String {
        self.rows().fold(String::new(), |mut buf, row| {
            if !buf.is_empty() {
                buf.push('\n');
            }
            buf.extend(row);
            buf
        })
    }

    fn align<F: Fn(&[char]) -> usize>(&mut self, width: usize, f: F) {
        for row in self.rows_mut() {
            assert!(row.len() <= width);
            let rotation = f(row);
            row.resize(width, ' ');
            row.rotate_right(rotation);
        }
    }
    /// Makes the grid rectangular by adding space characters to the *end* of short rows.
    pub fn align_left(&mut self, width: usize) {
        self.align(width, |_| 0);
    }
    /// Makes the grid rectangular by adding space characters to the *start* of short rows.
    pub fn align_right(&mut self, width: usize) {
        self.align(width, |row| width - row.len());
    }
    /// Makes the grid rectangular by adding space characters on either side of short rows.
    pub fn align_center(&mut self, width: usize) {
        self.align(width, |row| (width - row.len()) / 2);
    }
    /// Align the grid such that instances of the delimiter line up.
    /// If a row has no delimiter, then its text is RIGHT-aligned on the PRE-delimiter side.
    /// This is used for decimal values.
    /// For example: `⍉¤[1.2345 12.345 123.45 1234.5 12345 1 12]`:
    /// ```ignore
    /// ╭─            
    /// ╷     1.2345  
    ///      12.345   
    ///     123.45    
    ///    1234.5     
    ///   12345       
    ///       1       
    ///      12       
    ///              ╯
    /// ```
    pub fn align_delimited_or_right(
        &mut self,
        delim: &[char],
        width_before: usize,
        width_after: usize,
    ) {
        let total_width = width_before + delim.len() + width_after;
        self.align(total_width, |row| match split_once(row, delim) {
            Some((left, _)) => width_before - left.len(),
            None => width_before - row.len(),
        });
    }
    /// Aligns the grid such that instances of the delimiter line up.
    /// If a row has no delimiter, then its text is LEFT-aligned on the POST-delimiter side.
    /// This is used for arrays of boxes, specifically when values have inline labels.
    /// For example: `⍉¤{□$ab 1 □$cdefg 2_3_4 5678}`:
    /// ```ignore
    /// ┌─                   
    /// ╷    ∙□ab: 1      │  
    ///   ────────────────┤  
    ///   ∙□cdefg: [2 3 4]│  
    ///   ────────────────┤  
    ///            ∙5678  │  
    ///                     ┘
    /// ```
    pub fn align_delimited_or_left(
        &mut self,
        delim: &[char],
        width_before: usize,
        width_after: usize,
    ) {
        let total_width = width_before + delim.len() + width_after;
        self.align(total_width, |row| match split_once(row, delim) {
            Some((left, _)) => width_before - left.len(),
            None => width_before + delim.len(),
        });
    }

    /// Ensures the grid has at least the specified `height`.
    /// If `center` is `true`, the original rows will be centered within the end result.
    pub fn ensure_height(&mut self, height: usize, center: bool) {
        assert!(height >= self.len_0());
        let diff = height - self.len_0();

        let pre_pad = if center { diff.div_ceil(2) } else { 0 };
        self.0.resize(height, vec![' '; self.len_1()]);
        self.0.rotate_right(pre_pad);
    }

    /// Ensures the grid has at least the specified `width`.
    /// If `center` is `true`, the original columns will be centered within the end result.
    pub fn ensure_width(&mut self, width: usize, center: bool) {
        assert!(width >= self.len_1());
        let diff = width - self.len_1();

        let pre_pad = if center { diff.div_ceil(2) } else { 0 };
        for row in self.rows_mut() {
            row.resize(width, ' ');
            row.rotate_right(pre_pad);
        }
    }

    /// Attempts to ensure the grid's width does not exceed `max_width`,
    /// by either truncating or wrapping its text depending on `array_shape`.
    ///
    /// A grid produced from formatting a rank-1 array will be wrapped using [wrap_as_tall_line].
    pub fn fit_to_terminal(&mut self, array_shape: &[usize], max_width: usize) {
        let desired_width = self.len_1();
        if desired_width <= max_width {
            return; // We have enough space
        }

        if array_shape.len() == 1 && array_shape[0] > 1 {
            self.wrap_as_tall_line(max_width);
        } else {
            let diff = desired_width - max_width;
            // The value is a grid, so there isn't really a better option than just truncating
            for row in self.rows_mut() {
                row.truncate(max_width);
                let last = row.last_mut().unwrap();
                if diff > 1 || !last.is_whitespace() {
                    *last = '…';
                }
            }
        }
    }

    /// Attempts to ensure the grid's width does not exceed `max_width`
    /// by wrapping its text until it's under the limit.
    ///
    /// The end result is intended to be similar to word wrap in a terminal or text editor,
    /// except that the text is wrapped "together" instead of independently wrapping each line.
    ///
    /// Doing this prevents wide multi-line grids from becoming an unreadable disaster of box-drawing characters.
    pub fn wrap_as_tall_line(&mut self, max_width: usize) {
        let height = self.len_0();
        let mut lines = vec![std::mem::take(self)];

        let mut ellipsis = Grid::from_scalar_shape('…', (height, 1));
        // This code mostly expects to be dealing with a multiline list,
        // so the top and bottom rows are going to be almost entirely blank
        ellipsis.0.first_mut().unwrap()[0] = ' ';
        ellipsis.0.last_mut().unwrap()[0] = ' ';

        while lines.last().unwrap().len_1() > max_width {
            let old_line = lines.last_mut().unwrap();
            let mut new_line = Grid::new();
            for row in old_line.rows_mut() {
                new_line.push(row.split_off(max_width - 1));
            }
            old_line.append_1(ellipsis.clone());
            lines.push(ellipsis.clone().join_1(new_line));
        }
        for line in &mut lines {
            let rows = &mut line.0;
            let bottom = rows.pop();
            let f = |c: &char| "… │║".contains(*c);
            while rows.last().is_some_and(|row| row.iter().all(f)) {
                rows.pop();
            }
            rows.extend(bottom);
        }
        lines.last_mut().unwrap().align_left(max_width);
        *self = lines.into_iter().reduce(Grid::join_0).unwrap();

        // Deduplicate completely-blank rows
        for y in (1..self.len_0()).rev() {
            if self.0[y - 1..=y].iter().flatten().all(|c| *c == ' ') {
                self.0.remove(y);
            }
        }
    }
}

fn all_same<T: PartialEq>(mut iter: impl Iterator<Item = T>) -> bool {
    match iter.next() {
        Some(first) => iter.all(|val| val == first),
        None => true,
    }
}

impl Metagrid<char> {
    /// Combines the sub-grids of this
    pub fn flatten(self) -> Grid<char> {
        assert!(self.is_meta_rectangular());
        self.0
            .into_iter()
            .map(|meta_row| {
                meta_row
                    .into_iter()
                    .reduce(Grid::join_1)
                    .unwrap_or_default()
            })
            .reduce(Grid::join_0)
            .unwrap_or_default()
    }

    /// Check whether the metagrid has "consistent" dimensions across the board, or more precisely, that:
    ///  - all meta-rows contain the same number of sub-grids
    ///  - each meta-row has only one unique height among its sub-grids
    ///  - each meta-column has only one unique width among the rows of its sub-grids
    ///
    /// It is necessary to establish this condition before "reducing" a Metagrid into a Grid.
    pub fn is_meta_rectangular(&self) -> bool {
        if !self.is_rectangular() {
            return false; // the meta-rows have jagged width
        }
        for meta_row in self.rows() {
            if !all_same(meta_row.iter().map(Grid::len_0)) {
                return false; // the sub-grids in this meta-row have jagged height
            }
        }
        for i1 in 0..self.len_1() {
            let meta_col = self.column(i1);
            if !all_same(meta_col.flat_map(Grid::rows).map(|sub_row| sub_row.len())) {
                return false; // the sub-rows in this meta-column have jagged width
            }
        }
        true
    }

    /// Makes the grid meta-rectangular by first ensuring each meta-row has a consistent height,
    /// then ensuring that each meta-column has a consistent width.
    pub fn align_cells(&mut self, column_alignment_fn: impl Fn(usize) -> ElemAlign) {
        assert!(self.is_rectangular());
        for y in 0..self.len_0() {
            self.align_row(y);
        }
        for x in 0..self.len_1() {
            self.align_column(x, column_alignment_fn(x));
        }
        assert!(self.is_meta_rectangular());
    }

    /// Ensures that the specified meta-row has a consistent height.
    pub fn align_row(&mut self, i0: usize) {
        let meta_row = &mut self.0[i0];
        let height = meta_row.iter().map(Grid::len_0).max().unwrap_or(0);
        for sub_grid in meta_row {
            assert!(sub_grid.is_rectangular());
            sub_grid.0.resize(height, vec![' '; sub_grid.len_1()]);
        }
    }

    /// Ensures that the specified meta-column has a consistent width,
    /// with alignment behavior specified by `align`.
    pub fn align_column(&mut self, i1: usize, align: ElemAlign) {
        let rows = self.column(i1).flat_map(|grid| grid.rows());
        match align {
            ElemAlign::Left | ElemAlign::Right | ElemAlign::Center => {
                let width = rows.map(|row| row.len()).max().unwrap_or(0);
                let grids = self.column_mut(i1);
                match align {
                    ElemAlign::Left => grids.for_each(|grid| grid.align_left(width)),
                    ElemAlign::Right => grids.for_each(|grid| grid.align_right(width)),
                    ElemAlign::Center => grids.for_each(|grid| grid.align_center(width)),
                    _ => unreachable!(),
                }
            }
            ElemAlign::DelimOrRight(delim) | ElemAlign::DelimOrLeft(delim) => {
                let mut width_before = 0;
                let mut width_after = 0;
                let mut width_no_delim = 0;

                let mut delim_found = false;

                for row in rows {
                    if let Some((left, right)) = split_once(row, delim) {
                        delim_found = true;
                        width_before = width_before.max(left.len());
                        width_after = width_after.max(right.len());
                    } else {
                        width_no_delim = width_no_delim.max(row.len());
                    }
                }

                let is_right = matches!(align, ElemAlign::DelimOrRight(_));
                if is_right {
                    width_before = width_before.max(width_no_delim);
                } else {
                    width_after = width_after.max(width_no_delim);
                }

                for grid in self.column_mut(i1) {
                    match (delim_found, is_right) {
                        (true, true) => {
                            grid.align_delimited_or_right(delim, width_before, width_after)
                        }
                        (true, false) => {
                            grid.align_delimited_or_left(delim, width_before, width_after)
                        }
                        (false, true) => grid.align_right(width_no_delim),
                        (false, false) => grid.align_left(width_no_delim),
                    }
                }
            }
        }
    }

    pub(super) fn add_dividers(
        &mut self,
        col_spacing_fn: impl Fn(usize) -> &'static [Line],
        row_spacing_fn: impl Fn(usize) -> &'static [Line],
    ) {
        let intersections = self.add_column_dividers(col_spacing_fn);
        assert!(self.is_meta_rectangular());
        self.add_row_dividers(&intersections, row_spacing_fn);
    }

    pub(super) fn add_column_dividers(
        &mut self,
        spacing_fn: impl Fn(usize) -> &'static [Line],
    ) -> Vec<&'static [Line]> {
        let mut intersections: Vec<&[Line]> = vec![&[]; self.len_1()];

        for x in (1..=self.len_1()).rev() {
            let col_lines = spacing_fn(x);
            if col_lines.is_empty() {
                continue;
            }

            let col_divider: Vec<char> = col_lines.iter().map(|l| l.vert()).collect();

            for meta_row in self.rows_mut() {
                let row_height = meta_row[0].len_0();
                meta_row.insert(x, Grid(vec![col_divider.clone(); row_height]));
            }
            intersections.insert(x, col_lines);
        }

        intersections
    }

    pub(super) fn add_row_dividers(
        &mut self,
        intersections: &[&[Line]],
        spacing_fn: impl Fn(usize) -> &'static [Line],
    ) {
        let col_widths = self.0[0].iter().map(Grid::len_1).collect::<Vec<_>>();

        for y in (1..=self.len_0()).rev() {
            let row_lines = spacing_fn(y);
            if row_lines.is_empty() {
                continue;
            }

            let row_divider = intersections
                .iter()
                .zip(&col_widths)
                .map(|(&col_lines, &col_width)| {
                    row_lines.iter().map(move |row_line| {
                        if col_lines.is_empty() {
                            vec![row_line.horiz(); col_width]
                        } else {
                            col_lines
                                .iter()
                                .map(|col_line| row_line.intersect(*col_line))
                                .collect()
                        }
                    })
                })
                .map(|iter| Grid(iter.collect()))
                .collect();

            self.0.insert(y, row_divider);
        }
    }
}

fn split_once<'a, T: PartialEq>(data: &'a [T], delim: &[T]) -> Option<(&'a [T], &'a [T])> {
    for i in 0..data.len() {
        let (left, tail) = data.split_at(i);
        if let Some(right) = tail.strip_prefix(delim) {
            return Some((left, right));
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Single,
    Double,
    OpenSingle,
    CloseSingle,
    OpenDouble,
    CloseDouble,
    ForceSingle,
    ForceDouble,
}

impl Line {
    pub fn set(n: usize) -> &'static [Line] {
        match n {
            0 => &[Line::Single],
            1 => &[Line::Double],
            2 => &[Line::OpenSingle, Line::CloseSingle],
            _ => &[Line::OpenDouble, Line::CloseDouble],
        }
    }
    pub fn trailing(n: usize) -> &'static [Line] {
        match n {
            0 => &[Line::OpenSingle],
            1 => &[Line::OpenDouble],
            2 => &[Line::OpenSingle, Line::ForceSingle],
            _ => &[Line::OpenDouble, Line::ForceDouble],
        }
    }
    pub fn vert(&self) -> char {
        match self {
            Line::Single | Line::OpenSingle | Line::CloseSingle | Line::ForceSingle => '│',
            Line::Double | Line::OpenDouble | Line::CloseDouble | Line::ForceDouble => '║',
        }
    }
    pub fn horiz(&self) -> char {
        match self {
            Line::Single | Line::OpenSingle | Line::CloseSingle | Line::ForceSingle => '─',
            Line::Double | Line::OpenDouble | Line::CloseDouble | Line::ForceDouble => '═',
        }
    }
    pub fn intersect(&self, column: Self) -> char {
        use Line::*;
        match (self, column) {
            (Single, Single) => '┼',
            (Single, Double) => '╫',
            (Single, OpenSingle) => '┤',
            (Single, CloseSingle) => '├',
            (Single, OpenDouble) => '╢',
            (Single, CloseDouble) => '╟',
            (Double, Single) => '╪',
            (Double, Double) => '╬',
            (Double, OpenSingle) => '╡',
            (Double, CloseSingle) => '╞',
            (Double, OpenDouble) => '╣',
            (Double, CloseDouble) => '╠',
            (OpenSingle, Single) => '┴',
            (OpenSingle, Double) => '╨',
            (OpenSingle, OpenSingle) | (ForceSingle, ForceSingle) => '┘',
            (OpenSingle, CloseSingle) => '└',
            (OpenSingle, OpenDouble) | (ForceSingle, ForceDouble) => '╜',
            (OpenSingle, CloseDouble) => '╙',
            (CloseSingle, Single) => '┬',
            (CloseSingle, Double) => '╥',
            (CloseSingle, OpenSingle) => '┐',
            (CloseSingle, CloseSingle) => '┌',
            (CloseSingle, OpenDouble) => '╖',
            (CloseSingle, CloseDouble) => '╓',
            (OpenDouble, Single) => '╧',
            (OpenDouble, Double) => '╩',
            (OpenDouble, OpenSingle) | (ForceDouble, ForceSingle) => '╛',
            (OpenDouble, CloseSingle) => '╘',
            (OpenDouble, OpenDouble) | (ForceDouble, ForceDouble) => '╝',
            (OpenDouble, CloseDouble) => '╚',
            (CloseDouble, Single) => '╤',
            (CloseDouble, Double) => '╦',
            (CloseDouble, OpenSingle) => '╕',
            (CloseDouble, CloseSingle) => '╒',
            (CloseDouble, OpenDouble) => '╗',
            (CloseDouble, CloseDouble) => '╔',
            (ForceSingle, _) => '─',
            (ForceDouble, _) => '═',
            (_, ForceSingle) => '│',
            (_, ForceDouble) => '║',
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn grid_of(v: &[&str]) -> Grid {
        Grid(v.iter().map(|s| s.chars().collect()).collect())
    }

    #[test]
    fn align_floats() {
        let mut g = grid_of(&["1.2345", "12.345", "123.45", "1234.5", "12345", "1", "12"]);
        g.align_delimited_or_right(&['.'], 5, 4);
        let expected = grid_of(&[
            "    1.2345",
            "   12.345 ",
            "  123.45  ",
            " 1234.5   ",
            "12345     ",
            "    1     ",
            "   12     ",
        ]);
        if g != expected {
            for (a, b) in g.rows().zip(expected.rows()) {
                assert_eq!(a, b);
            }
        }
        assert_eq!(g, expected);
    }

    #[test]
    fn align_labeled_boxes() {
        let mut g = grid_of(&["∙□ab: 1", "∙□cdefg: [2 3 4 5 6]", "∙7890", "∙□hijklmn: @x"]);
        g.align_delimited_or_left(&[':', ' '], 9, 11);
        let expected = grid_of(&[
            "     ∙□ab: 1          ",
            "  ∙□cdefg: [2 3 4 5 6]",
            "           ∙7890      ",
            "∙□hijklmn: @x         ",
        ]);
        if g != expected {
            for (a, b) in g.rows().zip(expected.rows()) {
                assert_eq!(a, b);
            }
        }
        assert_eq!(g, expected);
    }
}
