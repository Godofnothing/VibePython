# Advanced Python features

# List comprehension simulation
def make_squares(n):
    result = []
    for i in range(n):
        result = result + [i * i]
    return result

squares = make_squares(10)
print("Squares:", squares)

# Dictionary operations
person = {"name": "Alice", "age": "30"}
print("Person:", person)
print("Name:", person["name"])

# Nested data structures
matrix = [[1, 2, 3], [4, 5, 6], [7, 8, 9]]
print("Matrix:", matrix)
print("Element at [1][2]:", matrix[1][2])

# Built-in functions
numbers = [3, 7, 1, 9, 4]
print("Numbers:", numbers)
print("Min:", min(numbers))
print("Max:", max(numbers))
print("Sum:", sum(numbers))
print("Length:", len(numbers))

# String repetition and list concatenation
print("=" * 20)
combined = [1, 2] + [3, 4]
print("Combined list:", combined)

# Type checking
print("Type of 42:", type(42))
print("Type of 3.14:", type(3.14))
print("Type of 'hello':", type("hello"))
print("Type of True:", type(True))
print("Type of None:", type(None))
