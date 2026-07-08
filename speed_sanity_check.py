import timeit
import textwrap
import textwrap2
from pprint import pprint
import time


def wrap_test():
    
    with open("text.txt") as f:
        text = f.read() 

        wrap_1 = textwrap.TextWrapper(width=30).wrap
        wrap_2 = textwrap2.TextWrapper(width=30).wrap
        t1 = wrap_1(text)
        t2 = wrap_2(text)
        
        def print_error(t1, t2):
            for l, (i, j) in enumerate(zip(t1, t2)):
                if i != j:
                    print("Row number:", l)
                    print("textwrap 1:", i)
                    print("textwrap 2:", j)
                    pprint(t1[:l + 1])
                    pprint(t2[:l + 1])
                    break
        
        if t1 != t2:
            print("wrap[custom-width]...error!")
            print_error(t1, t2)
            
        else:
            indent_count = 1
            textwrap1_time = round(timeit.timeit(lambda: wrap_1(text), globals=globals(), number=indent_count), 6)
            textwrap2_time = round(timeit.timeit(lambda: wrap_2(text), globals=globals(), number=indent_count), 6)
            percentages = round((textwrap1_time - textwrap2_time) * 100 / textwrap1_time, 2)
            print(f">>> wrap[custom-width]...OK ({indent_count}): ({percentages}%)\n     textwrap_time: {textwrap1_time}, textwrap2_time: {textwrap2_time}")            
            
            t = time.time()
            wrap_1(text)
            print("Time 2:", time.time() - t)

def main():
    with open("Cargo.lock") as f:
        text = f.read()
        
        # ******* indent, no func *******
        indent_count = 10000
        textwrap_time = round(timeit.timeit(lambda: textwrap.indent(text, 'prefix-'), globals=globals(), number=indent_count), 6)
        textwrap2_time = round(timeit.timeit(lambda: textwrap2.indent(text, 'prefix-'), globals=globals(), number=indent_count), 6)
        
        assert textwrap2_time < textwrap_time, f"{textwrap_time} vs {textwrap2_time}"
        percentages = round((textwrap_time - textwrap2_time) * 100 / textwrap_time, 2)
        print(f">>> indent, no func ({indent_count}): ({percentages}%)\n     textwrap_time: {textwrap_time}, textwrap2_time: {textwrap2_time}")
        
        # ******* indent, with func *******
        indent_count = 10000
        textwrap_time = round(timeit.timeit(lambda: textwrap.indent(text, 'prefix-', lambda l: not l.startswith("test")), globals=globals(), number=indent_count), 6)
        textwrap2_time = round(timeit.timeit(lambda: textwrap2.indent(text, 'prefix-', lambda l: not l.startswith("test")), globals=globals(), number=indent_count), 6)
        
        # assert textwrap_time >= textwrap2_time, f"{textwrap_time} vs {textwrap2_time}"
        percentages = round((textwrap_time - textwrap2_time) * 100 / textwrap_time, 2)
        print(f">>> indent, with func ({indent_count}): ({percentages}%)\n     textwrap_time: {textwrap_time}, textwrap2_time: {textwrap2_time}")        
        # ******* wrap[custom-width] *******
        wrap_test()
    
    

if __name__ == '__main__':
    main()
    
    
