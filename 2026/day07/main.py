import re
import sys


from sympy import Symbol, Eq, linsolve, solve, nsolve


def main():
    if len(sys.argv) != 2:
        print("USAGE: python main.py [input_file]")
        return

    with open(sys.argv[1], "r") as infile:
        input_content = infile.read()

    print(f"A: {solve_a(input_content)}")
    print(f"B: {solve_b(input_content)}")


def process_input(input: str) -> tuple[dict, list]:
    known = {}
    rules = []

    for line in input.strip().split("\n"):
        if match := re.match(r"(\w+) is at ([\w,]+)", line):
            name = match.group(1)
            coords = [int(x) for x in match.group(2).split(",")]

            known[name] = coords

        if match := re.match(r"(\w+) is between (\w+) and (\w+)", line):
            rules.append((match.group(1), ("between", match.group(2), match.group(3))))

        if match := re.match(r"(\w+) is ([\w,\+-]+) from (\w+)", line):
            coords = [int(x) for x in match.group(2).split(",")]
            rules.append((match.group(1), ("translate", coords, match.group(3))))

    return known, rules


def solve_a(input) -> int:
    known, unknown = process_input(input)

    while "SHOVEL" not in known:
        to_del = []

        for var, rule in unknown:
            if var in known:
                continue

            if rule[0] == "between" and rule[1] in known and rule[2] in known:
                x0, y0 = known[rule[1]]
                x1, y1 = known[rule[2]]

                known[var] = ((x0 + x1) // 2, (y0 + y1) // 2)

                to_del.append(var)
            elif rule[0] == "translate" and rule[2] in known:
                tx, ty = rule[1]
                x, y = known[rule[2]]

                known[var] = (x + tx, y + ty)
                to_del.append(var)

    return known["SHOVEL"]


def solve_b(input) -> tuple:
    known, rules = process_input(input)

    equations = []
    vars_dict = {}

    def add_var(x):
        if x not in vars_dict:
            vars_dict[x] = (Symbol(x + "_x"), Symbol(x + "_y"))

    for var, rule in rules:
        add_var(var)

        if rule[0] == "between":
            if rule[1] not in known:
                add_var(rule[1])
            if rule[2] not in known:
                add_var(rule[2])
        elif rule[0] == "translate":
            if rule[2] not in known:
                add_var(rule[2])

    all_vars = []
    for name in vars_dict:
        x, y = vars_dict[name]
        all_vars += [x, y]

    def get_var(x):
        if x in known:
            return known[x]
        return vars_dict[x]

    for var, rule in rules:
        x, y = get_var(var)

        if rule[0] == "between":
            x0, y0 = get_var(rule[1])
            x1, y1 = get_var(rule[2])

            equations.append(Eq((x0 + x1) / 2 - x, 0))
            equations.append(Eq((y0 + y1) / 2 - y, 0))

        elif rule[0] == "translate":
            tx, ty = rule[1]
            x0, y0 = get_var(rule[2])

            equations.append(Eq(x0 + tx - x, 0))
            equations.append(Eq(y0 + ty - y, 0))

    x, y = get_var("X")

    solution = solve(equations, all_vars, dict=True)[0]

    return solution[x], solution[y]


if __name__ == "__main__":
    main()
