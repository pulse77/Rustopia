void FUN_1401fb5c8(undefined8 param_1)
{
  int iVar1;
  undefined8 *puVar2;
  void *pvVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  undefined8 uVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  uint uVar11;
  undefined1 auStack_168 [32];
  uint local_148;
  undefined4 local_140;
  undefined8 local_138;
  float local_130;
  float local_12c;
  void *local_120;
  undefined1 local_118 [16];
  undefined8 local_108;
  undefined8 local_100;
  float local_f8 [2];
  undefined1 local_f0 [8];
  undefined1 local_e8 [8];
  undefined1 local_e0 [16];
  undefined8 local_d0;
  undefined8 local_c8;
  undefined8 local_c0;
  undefined1 local_b8;
  undefined7 uStack_b7;
  undefined8 local_a8;
  ulonglong local_a0;
  ulonglong local_98;
  local_c0 = 0xfffffffffffffffe;
  local_98 = DAT_1403fff60 ^ (ulonglong)auStack_168;
  FUN_14002f318(local_f0,param_1);
  puVar2 = (undefined8 *)FUN_14008b224(&local_b8,&local_138);
  if (0xf < (ulonglong)puVar2[3]) {
    puVar2 = (undefined8 *)*puVar2;
  }
  FUN_1400999a8("Parentpos is %s",puVar2);
  if (0xf < local_a0) {
    FUN_140004184(CONCAT71(uStack_b7,local_b8),local_a0 + 1,1);
  }
  local_120 = (void *)0x0;
  FUN_14002f3ec(param_1,&local_120);
  pvVar3 = operator_new(0x160);
  uVar7 = 0;
  uVar4 = uVar7;
  local_120 = pvVar3;
  if (pvVar3 != (void *)0x0) {
    local_c8 = 0xf;
    local_d0 = 0;
    local_e0[0] = 0;
    FUN_140004e60(local_e0,"TouchControlsBG",0xf);
    uVar4 = FUN_14001d394(pvVar3,local_e0);
  }
  uVar5 = FUN_14001daa8(param_1,uVar4);
  fVar8 = DAT_14040b510;
  DAT_14040b4c8 = DAT_14040b4c8 + 0.0;
  FUN_140091160(local_f8,0x41f00000,0x41f00000);
  fVar9 = (fVar8 - local_f8[0]) * 0.5 - local_f8[0];
  uVar11 = DAT_14040b534 ^ 0x80000000;
  local_138 = local_118;
  local_100 = 0xf;
  local_108 = 0;
  local_118[0] = 0;
  DAT_14040b594 = fVar9;
  FUN_140004e60(local_118,"interface/large/left_arrow.rttex",0x20);
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,"TouchLeft",9);
  local_148 = uVar11;
  uVar6 = FUN_140021458(uVar5,&local_b8,local_118,local_f8[0]);
  local_138 = operator_new(0x148);
  uVar4 = uVar7;
  if (local_138 != (void *)0x0) {
    uVar4 = FUN_14004ea64(local_138);
  }
  FUN_14001e3b0(uVar6,uVar4);
  DAT_14040b4c8 = DAT_14040b4c8 + 148600.0;
  FUN_14002ac50(uVar6,0);
  local_138 = (undefined1 *)CONCAT44(0x43fa0000,fVar9);
  FUN_14002d574(uVar6,&local_138,1);
  FUN_14020a70c(uVar6,0x7a126);
  iVar1 = FUN_1402d3d58();
  if (iVar1 % 100 == 0x3b) {
    DAT_14040b4c8 = DAT_14040b4c8 + (float)(int)DAT_14040b4c0;
  }
  FUN_14002f180(&local_138,uVar6);
  local_138 = &local_b8;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,"interface/large/right_arrow.rttex",0x21);
  local_100 = 0xf;
  local_108 = 0;
  local_118[0] = 0;
  FUN_140004e60(local_118,"TouchRight",10);
  local_148 = uVar11;
  uVar6 = FUN_140021458(uVar5,local_118,&local_b8,fVar8 - local_f8[0]);
  local_138 = operator_new(0x148);
  uVar4 = uVar7;
  if (local_138 != (void *)0x0) {
    uVar4 = FUN_14004ea64(local_138);
  }
  FUN_14001e3b0(uVar6,uVar4);
  FUN_14002ac50(uVar6,3);
  local_138 = (undefined1 *)CONCAT44(0x43fa0000,fVar9);
  FUN_14002d574(uVar6,&local_138,1);
  FUN_14020a70c(uVar6,0x7a127);
  FUN_14008fc8c();
  local_138 = &local_b8;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,"interface/large/jump_wide_icon.rttex",0x24);
  local_100 = 0xf;
  local_108 = 0;
  local_118[0] = 0;
  FUN_140004e60(local_118,"JumpWideButton",0xe);
  local_148 = uVar11;
  uVar6 = FUN_140021458(uVar5,local_118,&local_b8,fVar8 * 0.5);
  local_138 = operator_new(0x118);
  uVar4 = uVar7;
  if (local_138 != (void *)0x0) {
    uVar4 = FUN_140050dfc(local_138);
  }
  FUN_14001e3b0(uVar6,uVar4);
  local_138 = (undefined1 *)CONCAT44(0x43fa0000,fVar9 + fVar9);
  FUN_14002d574(uVar6,&local_138,1);
  FUN_14002f4b0(local_e8,uVar6);
  FUN_14002f584(uVar6,local_e8);
  FUN_14002ac50(uVar6,2);
  FUN_14020a70c(uVar6,0x7a158);
  local_130 = fVar9 / 3.5;
  local_138 = (undefined1 *)CONCAT44(fVar9 / 5.0,local_130);
  local_12c = 0.0;
  FUN_14002adc8(uVar6,&local_138);
  fVar9 = DAT_14040b508 + DAT_14040b510;
  fVar8 = (float)FUN_14008fc8c();
  fVar8 = fVar8 - fVar9;
  iVar1 = FUN_14008fc68();
  if (0x640 < iVar1) {
    fVar8 = fVar8 * 0.7;
  }
  fVar9 = fVar8 * 0.5 + fVar9;
  _DAT_14040b4c4 = _DAT_14040b4c4 + 0x44;
  fVar10 = fVar8 * 0.5 * 0.8;
  local_138 = &local_b8;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,"interface/large/jump_icon.rttex",0x1f);
  local_100 = 0xf;
  local_108 = 0;
  local_118[0] = 0;
  FUN_140004e60(local_118,"JumpButton",10);
  local_148 = uVar11;
  uVar6 = FUN_140021458(uVar5,local_118,&local_b8,fVar9 - fVar8 * 0.25);
  local_138 = operator_new(0x148);
  uVar4 = uVar7;
  if (local_138 != (void *)0x0) {
    uVar4 = FUN_14004ea64(local_138);
  }
  FUN_14001e3b0(uVar6,uVar4);
  local_138 = (undefined1 *)CONCAT44(0x43fa0000,fVar10);
  FUN_14002d574(uVar6,&local_138,1);
  FUN_14002ac50(uVar6,5);
  FUN_14020a70c(uVar6,0x7a158);
  local_138 = (undefined1 *)((ulonglong)(uint)(fVar10 * 0.25) << 0x20);
  local_130 = 0.0;
  local_12c = fVar10 * 0.5;
  FUN_14002adc8(uVar6,&local_138);
  local_138 = &local_b8;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,"interface/large/punch_icon.rttex",0x20);
  local_100 = 0xf;
  local_108 = 0;
  local_118[0] = 0;
  FUN_140004e60(local_118,"PunchButton",0xb);
  local_148 = uVar11;
  uVar4 = FUN_140021458(uVar5,local_118,&local_b8,fVar9 + fVar8 * 0.25);
  local_138 = operator_new(0x148);
  if (local_138 != (void *)0x0) {
    uVar7 = FUN_14004ea64(local_138);
  }
  FUN_14001e3b0(uVar4,uVar7);
  iVar1 = FUN_1402d3d58();
  if (iVar1 % 100 == 0x56) {
    DAT_14040b4c8 = DAT_14040b4c8 + (float)(int)DAT_14040b4c0;
  }
  local_138 = (undefined1 *)CONCAT44(0x43fa0000,fVar10);
  FUN_14002d574(uVar4,&local_138,CONCAT31((int3)((uint)(iVar1 % 100) >> 8),1));
  FUN_14002ac50(uVar4,5);
  FUN_14020a70c(uVar4,0x7a12e);
  local_138 = (undefined1 *)((ulonglong)(uint)(fVar10 * 0.25) << 0x20);
  local_130 = 0.0;
  local_12c = fVar10 * 0.5;
  FUN_14002adc8(uVar4,&local_138);
  _DAT_14040b4c4 = _DAT_14040b4c4 + 0x45;
  FUN_14001e0f4(param_1,uVar5);
  FUN_1401fc91c();
  FUN_1401fbe24();
  local_140 = FUN_1400068b8();
  local_148 = 0x3f000000;
  FUN_140025f74(uVar5,1,500,0x32);
  _DAT_14040b4c4 = _DAT_14040b4c4 - ((int)DAT_14040b4c0 + (int)DAT_14040b4c8);
  return;
}