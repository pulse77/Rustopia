
undefined1 FUN_1400b9544(longlong param_1)

{
  char cVar1;
  undefined4 uVar2;
  int iVar3;
  undefined8 uVar4;
  undefined1 uVar5;
  
  cVar1 = FUN_14027220c(*(undefined2 *)(param_1 + 0x1c));
  uVar5 = 0;
  if (cVar1 != '\0') {
    uVar4 = FUN_1400a2050();
    uVar2 = FUN_1400077e8(uVar4);
    iVar3 = FUN_140008a88(uVar2);
    if ((*(int *)(param_1 + 0x17f0) != 0) &&
       (*(uint *)(param_1 + 0x16c4) <= (uint)(iVar3 - *(int *)(param_1 + 0x17f0)))) {
      uVar5 = 1;
    }
  }
  return uVar5;
}


