void FUN_140007558(longlong param_1)

{
  longlong lVar1;
  undefined8 uVar2;
  longlong *plVar3;

  FUN_140062d4c(param_1 + 0x2e0);
  FUN_1400a7714();
  lVar1 = FUN_1400a2098();
  if (lVar1 != 0) {
    uVar2 = FUN_1400a2098();
    FUN_14006824c(uVar2);
  }
  lVar1 = FUN_1400a20b8();
  if (lVar1 != 0) {
    plVar3 = (longlong *)FUN_1400a20b8();
    (**(code **)(*plVar3 + 0x50))(plVar3);
  }
  FUN_14000b160(param_1 + 0xa8,0);
  return;
}
