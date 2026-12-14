/* Random(int) */

int Random(int param_1)

{
  int iVar1;
  int iVar2;
  
  if (param_1 == 0) {
    iVar2 = 0;
  }
  else {
    iVar2 = rand();
    iVar1 = 0;
    if (param_1 != 0) {
      iVar1 = iVar2 / param_1;
    }
    iVar2 = iVar2 - iVar1 * param_1;
  }
  return iVar2;
}
