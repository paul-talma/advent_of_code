path = './2025/day07/test.txt'


class Splitter:
    def __init__(self, x, y):
        self.x = x
        self.y = y
        self.splits = None
        self.children = None

    def __str__(self):
        return f'loc: {self.x}, {self.y}. splits: {self.splits}'

    def __repr__(self):
        return self.__str__()


def get_map(path):
    with open(path, 'r') as f:
        lines = [l.strip() for l in f.readlines()]
    return [list(l) for l in lines]


def part1():
    map = get_map(path)
    split_count = 0
    for row_id, row in enumerate(map):
        for col_id, item in enumerate(row):
            if item == 'S':
                map[row_id + 1][col_id] = '|'
            elif item == '|':
                split_count += propagate_beam(map, row_id, col_id)

    print(split_count)
    return map


def propagate_beam(map, row_id, col_id):
    if row_id < len(map) - 1:
        below = map[row_id + 1][col_id]
        if below == '^':
            split_beam(map, row_id + 1, col_id)
            return 1
        if below == '.':
            map[row_id + 1][col_id] = '|'
    return 0


def split_beam(map, row_id, col_id):
    if col_id > 0 and map[row_id][col_id - 1] == '.':
        map[row_id][col_id - 1] = '|'
    if col_id < len(map[0]) - 1 and map[row_id][col_id + 1] == '.':
        map[row_id][col_id + 1] = '|'


def display_output(map):
    for l in map:
        print(''.join(l))


def input_part_2(path):
    with open(path, 'r') as f:
        lines = [l.strip() for l in f.readlines()]

    splitters = []
    for i, line in enumerate(lines):
        for j, point in enumerate(line):
            if point == '^':
                splitters.append(Splitter(i, j))
    return splitters


def get_graph(map):
    root = find_root(map)


def find_root(map):
    for i, line in enumerate(map):
        for j, char in enumerate(line):
            if char == 'S':
                while 


def part2():
    map = get_map(path)
    graph = get_graph(map)


map = part1()
display_output(map)
