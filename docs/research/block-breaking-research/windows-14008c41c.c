ulonglong FUN_14008c41c(int param_1)

{
  int iVar1;
  ulonglong uVar2;
  
  if (param_1 == 0) {
    uVar2 = 0;
  }
  else {
    iVar1 = FUN_1402d3d58();
    uVar2 = (longlong)iVar1 % (longlong)param_1 & 0xffffffff;
  }
  return uVar2;
}
