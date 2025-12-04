
long compN(long i, long r){
  long  R, I, b, n;
  I = i;
  R = r;
  n=0;
  b = I * I;
  while (n<=26 && R * R + b < 10000){
    I = (2 * R * I) + i;
    R = (R * R -b) + r;
    b = I * I;
    n=n+1;
  }
  return n;
}

int main(){
    return compN(5,5);
}
