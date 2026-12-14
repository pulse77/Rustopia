/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401f27d8(undefined8 param_1,undefined4 *param_2)

{
  undefined8 *puVar1;
  longlong *plVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined4 *puVar6;
  float fVar7;
  undefined1 auStack_138 [32];
  undefined4 local_118;
  code *local_108;
  undefined1 local_100 [16];
  undefined8 local_f0;
  undefined8 local_e8;
  undefined1 local_e0 [16];
  undefined8 local_d0;
  undefined8 local_c8;
  undefined8 local_c0;
  undefined1 local_b0 [32];
  undefined1 local_90;
  undefined7 uStack_8f;
  undefined8 local_80;
  ulonglong local_78;
  undefined1 local_70 [56];
  ulonglong local_38;
  
  local_c0 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_138;
  local_108 = (code *)local_100;
  local_e8 = 0xf;
  local_f0 = 0;
  local_100[0] = 0;
  FUN_140004e60(local_100,"interface/cross.rttex",0x15);
  local_c8 = 0xf;
  local_d0 = 0;
  local_e0[0] = 0;
  FUN_140004e60(local_e0,"button_quick_exit",0x11);
  local_118 = 0xc1400000;
  lVar4 = FUN_140021748(param_1,local_e0,local_100,*param_2);
  local_108 = FUN_1401e8c00;
  FUN_14003132c(local_70,&local_108);
  local_78 = 0xf;
  local_80 = 0;
  local_90 = 0;
  FUN_140004e60(&local_90,"OnButtonSelected",0x10);
  uVar5 = FUN_14006a564(lVar4 + 0x88,&local_90);
  FUN_14003175c(uVar5,local_b0,local_70,0);
  FUN_140082dac(local_b0);
  if (0xf < local_78) {
    FUN_140004184(CONCAT71(uStack_8f,local_90),local_78 + 1,1);
  }
  local_78 = 0xf;
  local_80 = 0;
  local_90 = 0;
  FUN_140012d98(local_70);
  puVar1 = (undefined8 *)(lVar4 + 0x78);
  if (puVar1 != (undefined8 *)0x0) {
    DAT_14040b494 = DAT_14040b494 + 1;
    plVar2 = (longlong *)*puVar1;
    plVar3 = (longlong *)*plVar2;
    while (plVar3 != plVar2) {
      DAT_14040b494 = DAT_14040b494 + 0x57;
      lVar4 = plVar3[2];
      if (lVar4 != 0) {
        fVar7 = (float)FUN_14008fc8c();
        local_78 = 0xf;
        local_80 = 0;
        local_90 = 0;
        FUN_140004e60(&local_90,"scale2d",7);
        puVar6 = (undefined4 *)FUN_14006a64c(lVar4 + 0x48,&local_90);
        *puVar6 = 3;
        puVar6[4] = fVar7 * 0.0009765625;
        puVar6[5] = fVar7 * 0.0009765625;
        if (*(longlong *)(puVar6 + 0x10) != 0) {
          FUN_14000b018(*(longlong *)(puVar6 + 0x10),puVar6);
        }
        if (local_78 < 0x10) {
          return;
        }
        FUN_140004184(CONCAT71(uStack_8f,local_90),local_78 + 1,1);
        return;
      }
      plVar2 = (longlong *)*puVar1;
    }
  }
  return;
}
