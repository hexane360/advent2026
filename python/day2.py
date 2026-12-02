#!/usr/bin/env python3

import typing as t
from pathlib import Path

import typer

N: int = 6


def to_color(v: int) -> str:
    match v:
        case 0: return 'r'
        case 1: return 'o'
        case 2: return 'y'
        case 3: return 'g'
        case 4: return 'b'
        case 5: return 'v'
        case _: raise ValueError(f"Invalid color '{v}'")


def parse_program(s: str) -> list[int]:
    program: list[int] = []

    for c in s:
        if c.isspace(): continue
        match c:
            case 'r': program.append(0)
            case 'o': program.append(1)
            case 'y': program.append(2)
            case 'g': program.append(3)
            case 'b': program.append(4)
            case 'v': program.append(5)
            case c: raise ValueError(f"Invalid color '{c}'")

    return program


def run_part1(program: list[int], verbosity: int) -> int:
    pos = 0
    dist = 0

    for color in program:
        signed_dist = N if pos == color else (color - pos) % N
        dist += abs(signed_dist)
        pos = color

        if verbosity > 0: print(f"Hop of {signed_dist:+2} to '{to_color(pos)}'")

    return dist


def run_part2(program: list[int], verbosity: int) -> int:
    counts = [0] * N
    for color in program:
        counts[color] += 1

    total = 0
    pos = 0

    while True:
        if verbosity > 0:
            print(f"self-hops of {counts[pos] * N} on {to_color(pos)}")
        total += counts[pos] * N
        counts[pos] = 0

        dists: list[tuple[int, int]] = []
        for new_pos in range(N):
            if not counts[new_pos]: continue
            dists.append((new_pos, (new_pos - pos) % N))
        if len(dists) == 0: break

        (new_pos, dist) = max(dists, key=lambda t: t[1])
        if verbosity > 0:
            print(f"hop of {dist} to {to_color(new_pos)}")

        total += dist
        counts[new_pos] -= 1
        pos = new_pos

    return total

def main(
    test: t.Annotated[bool, typer.Option(help="Run test data")] = False,
    verbosity: t.Annotated[int, typer.Option("-v", count=True, help="Increase verbosity")] = 0
):
    input_folder = Path(__file__).absolute().parent.parent / 'input'
    input_path = input_folder / ('day2_test.txt' if test else 'day2.txt')

    with open(input_path) as f:
        for (i, line) in enumerate(f):
            program = parse_program(line)

            print(f"Program #{i+1}:")

            dist = run_part1(program, verbosity)
            print(f"Total dist: {dist}")
            dist = run_part2(program, verbosity)
            print(f"Rearranged dist: {dist}")



if __name__ == '__main__':
    typer.run(main)