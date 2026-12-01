#!/usr/bin/env python3

import math
import typing as t
from pathlib import Path

import typer


def process_counts(counts: dict[int, int], path: str | Path):
    with open(path) as f:
        for line in f:
            k = int(line)
            try:
                counts[k] += 1
            except KeyError:
                counts[k] = 1


def main(
    test: t.Annotated[bool, typer.Option(help="Run test data")] = False,
    verbosity: t.Annotated[int, typer.Option("-v", count=True, help="Increase verbosity")] = 0
):
    input_folder = Path(__file__).absolute().parent.parent / 'input'
    input_path = input_folder / ('day1_test.txt' if test else 'day1.txt')

    d: dict[int, int] = {}
    process_counts(d, input_path)
    entries = list(d.items())
    del d
    entries.sort(key=lambda t: t[1], reverse=True)

    if verbosity > 0:
        print("Counts:")
        for (k, v) in entries:
            print(f"{k:5} {v:5}")

    prod = math.prod(row[0] for row in entries[:3])
    print(f" Most common: {prod}")
    prod = math.prod(row[0] for row in entries[-3:])
    print(f"Least common: {prod}")


if __name__ == '__main__':
    typer.run(main)