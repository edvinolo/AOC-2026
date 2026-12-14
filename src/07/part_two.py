import numpy as np
import numpy.linalg as nl

def solve(path):
    vars = {}
    i = 0
    n_eqs = 0
    with open(path,'r') as f:
        for line in f:
            n_eqs += 1
            s = line.split()
            if len(s) == 4:
                i += insert(vars,s[0],i)
            elif len(s) == 5:
                i += insert(vars,s[0],i)
                i += insert(vars,s[-1],i)
            else:
                i += insert(vars,s[0],i)
                i += insert(vars,s[-3],i)
                i += insert(vars,s[-1],i)

    n_vars = i
    A = np.zeros((2*n_eqs,2*n_vars),dtype=float)
    RHS = np.zeros(2*n_eqs,dtype=float)

    i = 0
    with open(path,'r') as f:
        for line in f:
            s = line.split()
            A[i,vars[s[0]]] = 1.0
            A[i+n_eqs,vars[s[0]]+n_vars] = 1.0
            if len(s) == 4:
                v = s[-1].split(',')
                x = float(v[0])
                y = float(v[1])
            elif len(s) == 5:
                v = s[2].split(',')
                x = float(v[0])
                y = float(v[1])
                A[i,vars[s[-1]]] = -1.0
                A[i+n_eqs,vars[s[-1]]+n_vars] = -1.0
            else:
                x = 0.0
                y = 0.0
                A[i,vars[s[-3]]] = -0.5
                A[i+n_eqs,vars[s[-3]]+n_vars] = -0.5
                A[i,vars[s[-1]]] = -0.5
                A[i+n_eqs,vars[s[-1]]+n_vars] = -0.5
            RHS[i] = x
            RHS[i+n_eqs] = y
            i += 1

    x_vec,res,rank,s = nl.lstsq(A,RHS)
    x = f"Part two: {round(x_vec[vars['X']])},{round(x_vec[vars['X']+n_vars])}"
    print(x)

def insert(vars,x,i):
    if vars.get(x) is None:
        vars[x] = i
        return 1
    return 0

solve('input.txt')