void FUN_140250794(longlong param_1,longlong param_2,float *param_3,float *param_4)

{
  ushort uVar1;
  longlong lVar2;
  undefined4 uVar3;
  float fVar4;
  float local_res8;
  float local_resc;
  float local_38;
  float local_34;
  float local_28;
  float local_24;
  
  FUN_14028f8e4(param_2,&local_res8);
  local_res8 = local_res8 + 16.0;
  local_resc = local_resc + 16.0;
  local_28 = *(float *)(param_1 + 0x10) * 0.5 + *(float *)(param_1 + 8);
  local_24 = *(float *)(param_1 + 0x14) * 0.5 + *(float *)(param_1 + 0xc);
  local_38 = local_res8;
  local_34 = local_resc;
  uVar3 = FUN_14008bb4c(&local_28,&local_38);
  fVar4 = (float)FUN_1402cfcd0();
  *param_3 = fVar4 * (DAT_14040b868 - DAT_14040b874 * 0.5);
  fVar4 = (float)FUN_1402d0260(uVar3);
  *param_4 = fVar4 * (DAT_14040b868 - DAT_14040b874 * 0.5);
  uVar1 = FUN_140292ca0(param_2);
  lVar2 = FUN_1400a20d8();
  FUN_1402504f0(param_1,*(undefined4 *)((ulonglong)uVar1 * 0x378 + *(longlong *)(lVar2 + 8)),
                *(undefined1 *)(param_2 + 10),*(undefined1 *)(param_2 + 0xb));
  *(undefined1 *)(param_1 + 0x184) = 0;
  if (*(char *)(param_1 + 0x165c) == '\x03') {
    *(undefined1 *)(param_1 + 0x165c) = 0;
  }
  return;
}
