from itertools import product

path = './2025/day08/test.txt'


def euclidean_dist(x, y):
    dist = 0
    for i, j in zip(x, y):
        dist += i * j
    return dist


def get_input(path):
    with open(path, 'r') as f:
        lines = [line.strip() for line in f.readlines()]
    lines = [line.split(',') for line in lines]
    lines = [list(map(int, line)) for line in lines]
    return lines


input = get_input(path)


class Edge:
    def __init__(self, x, y):
        self.length = euclidean_dist(x, y)
        self.x = x
        self.y = y

    def __repr__(self):
        return f'Node 1: ({self.x[0]}, {self.x[1]}, {self.x[2]})\nNode2: ({self.y[0]}, {self.y[1]}, {self.y[2]})'


class Network:
    def __init__(self):
        self.net = set()


def part1():
    edges = [Edge(x, y) for (x, y) in product(input, input)]
    print(edges)


part1()
