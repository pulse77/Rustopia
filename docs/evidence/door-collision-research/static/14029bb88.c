void FUN_14029bb88(longlong param_1,undefined8 param_2)

{
  char cVar1;
  undefined2 uVar2;
  
  *(int *)(param_1 + 0x140) = *(int *)(param_1 + 0x140) + 1;
  uVar2 = FUN_140292ca0(param_2);
  cVar1 = FUN_14027c04c(uVar2);
  if (cVar1 != '\0') {
    *(undefined8 *)(param_1 + 0x138) = param_2;
  }
  return;
}
