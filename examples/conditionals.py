# Conditional statements

def check_number(n):
    if n > 0:
        print(n, "is positive")
    elif n < 0:
        print(n, "is negative")
    else:
        print(n, "is zero")

# Test conditions
check_number(10)
check_number(-5)
check_number(0)

# Nested conditions
def describe_age(age):
    if age < 13:
        print("Child")
    elif age < 20:
        if age < 18:
            print("Teenager")
        else:
            print("Young adult")
    else:
        print("Adult")

describe_age(10)
describe_age(16)
describe_age(19)
describe_age(25)

# Logical operators
x = 15
if x > 10 and x < 20:
    print(x, "is between 10 and 20")

if x < 10 or x > 20:
    print(x, "is outside 10-20 range")
else:
    print(x, "is in 10-20 range")
