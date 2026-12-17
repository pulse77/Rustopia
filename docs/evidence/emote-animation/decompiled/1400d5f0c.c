bool FUN_1400d5f0c(longlong param_1,char param_2)
{
  bool bVar1;
  bVar1 = false;
  if (param_2 == '\0') {
    return *(char *)(param_1 + 0x1294) == '\b';
  }
  if ((*(char *)(param_1 + 0x1294) == '\b') || (*(char *)(param_1 + 0x1294) == '\x19')) {
    bVar1 = true;
  }
  return bVar1;
}
