void FUN_140afd0c0(longlong param_1)

{
  undefined8 uStack_28;
  undefined4 uStack_20;
  undefined2 uStack_1c;
  undefined2 uStack_1a;
  undefined8 uStack_18;
  undefined8 uStack_10;
  
  uStack_20 = 0x772e6e72;
  uStack_1c = 0x7661;
  uStack_1a = 0;
  uStack_18 = 0xe;
  uStack_10 = 0xf;
  uStack_28 = 0x75622f6f69647561;
  FUN_140b05ec0(0x75622f6f69647561,&uStack_28);
  if (*(longlong *)(param_1 + 0x128) == 0) {
    *(uint *)(param_1 + 0x13c) = *(uint *)(param_1 + 0x13c) | 0x40;
  }
  FUN_1409b8f00(param_1 + 0x368,0);
  return;
}
