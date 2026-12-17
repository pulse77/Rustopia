int FUN_14008c444(int param_1,int param_2)
{
  int iVar1;
  if (param_1 != param_2) {
    iVar1 = FUN_1402d3d58();
    param_1 = param_1 + iVar1 % (param_2 - param_1);
  }
  return param_1;
}
