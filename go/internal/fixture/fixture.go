// Package fixture reads the shared tab-separated oracle tables.
package fixture

import (
	"bufio"
	"fmt"
 "io/fs"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
)

// Table contains the header columns and the data fields of each row.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a tab-separated table, skipping comment lines.
func Read(path string) (*Table, error) {
    return ReadFS(os.DirFS(filepath.Dir(path)), filepath.Base(path))
}

// ReadFS reads a tab-separated table from the supplied filesystem.
func ReadFS(files fs.FS, name string) (*Table, error) {
    data, err := fs.ReadFile(files, name)
    if err != nil {
        return nil, fmt.Errorf("read fixture: %w", err)
    }

	table := &Table{}
	scanner := bufio.NewScanner(strings.NewReader(string(data)))
	scanner.Buffer(nil, len(data)+1)
	for line := 1; scanner.Scan(); line++ {
		text := scanner.Text()
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", line, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("scan fixture: %w", err)
	}
	return table, nil
}

// Col returns the index of name, or -1 if it is absent.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a number; a dash means the field is absent.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("fixture number %q: %w", field, err)
	}
	return v, true, nil
}

// Floats parses a separated list; a dash means no values.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, 0, len(fields))
	for _, part := range fields {
		value, ok, err := Float(part)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("missing number in list %q", field)
		}
		values = append(values, value)
	}
	return values, nil
}
