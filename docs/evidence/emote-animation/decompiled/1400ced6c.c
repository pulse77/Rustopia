void FUN_1400ced6c(longlong param_1,char param_2,undefined8 param_3,undefined8 param_4)
{
  byte bVar1;
  char cVar2;
  undefined2 uVar3;
  longlong lVar4;
  longlong lVar5;
  float *pfVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  undefined4 local_res8;
  undefined4 local_resc;
  undefined1 local_res18 [8];
  undefined4 in_stack_ffffffffffffff48;
  cVar2 = FUN_1402721f8(*(undefined2 *)(param_1 + 0x10));
  if (cVar2 == '\0') {
    return;
  }
  if (param_2 == '\0') {
    return;
  }
  if (*(char *)(param_1 + 0x1294) == '\x06') {
    return;
  }
  lVar4 = FUN_1401b4b9c();
  DAT_14040a874 = DAT_14040a874 + 0x53;
  fVar12 = *(float *)(param_1 + 0x1250) + *(float *)(param_1 + 0x1230);
  lVar4 = lVar4 + 200;
  DAT_14040a878 = DAT_14040a878 + 8.0 + 186125.0;
  fVar9 = *(float *)(param_1 + 0x1234);
  if (*(char *)(param_1 + 0x130d) == '\0') {
    if (*(char *)(param_1 + 0x1294) != '\t') goto LAB_1400cef40;
    DAT_14040a878 = DAT_14040a878 + 82357.1;
    lVar5 = FUN_1402461bc(*(undefined8 *)(param_1 + 0x15d0));
    if (lVar5 == 0) goto LAB_1400cef40;
    DAT_14040a874 = DAT_14040a874 + 0x37;
    local_res8 = 0;
    local_resc = 0;
    pfVar6 = (float *)FUN_1400d58e0(local_res18,param_1 + 0x1240,&local_res8,param_1 + 0x132c,
                                    CONCAT31((int3)((uint)in_stack_ffffffffffffff48 >> 8),
                                             *(byte *)(lVar5 + 8) >> 5) & 0xffffff01);
  }
  else {
    lVar5 = FUN_1402461bc(*(undefined8 *)(param_1 + 0x15d0));
    if (lVar5 == 0) goto LAB_1400cef40;
    DAT_14040a874 = DAT_14040a874 + 1;
    bVar1 = *(byte *)(lVar5 + 8);
    uVar3 = FUN_140292ca0(lVar5);
    pfVar6 = (float *)FUN_1400d59c4(&local_res8,param_1 + 0x1240,param_1 + 0x132c,
                                    CONCAT71((int7)((ulonglong)param_4 >> 8),bVar1 >> 5) &
                                    0xffffffffffffff01,1,uVar3,0x41200000,0x41000000,0x40000000,
                                    0x41200000);
  }
  fVar9 = pfVar6[1];
  fVar12 = *pfVar6;
LAB_1400cef40:
  DAT_14040a878 = DAT_14040a878 + 6784.28;
  fVar7 = (float)FUN_14008c478();
  fVar8 = (float)FUN_14009045c(0x708);
  fVar8 = (fVar8 * 2.0 + (fVar7 - 9.0)) * *(float *)(param_1 + 0x132c) + fVar12;
  fVar7 = (float)FUN_14009045c(1000);
  fVar9 = floorf(fVar9);
  fVar9 = fVar9 + ((fVar7 * 2.0 - 34.0) + *(float *)(param_1 + 0x1254)) *
                  *(float *)(param_1 + 0x1330);
  if (*(short *)(param_1 + 0x16) == 0x1cd8) {
    if (DAT_14040a878 < 93.2213) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    DAT_14040a874 = DAT_14040a874 + 0xb;
    fVar9 = fVar9 - *(float *)(param_1 + 0x1330) * 6.0;
  }
  if (*(char *)(param_1 + 0x1265) == '\0') {
    fVar7 = 5.0;
  }
  else {
    fVar7 = -5.0;
  }
  fVar7 = fVar7 * *(float *)(param_1 + 0x132c);
  fVar10 = (float)FUN_14008c478();
  fVar11 = (float)FUN_14009045c(0x708);
  fVar12 = fVar12 - (fVar11 * 2.0 + fVar10 + 4.0) * 0.5 * *(float *)(param_1 + 0x132c);
  FUN_14019a410(lVar4,0x112,fVar7 + fVar8,fVar9,0,0x3f800000,(float)*(ushort *)(param_1 + 0x10),0);
  DAT_14040a878 = DAT_14040a878 + 56298.2;
  FUN_14019a410(lVar4,0x112,fVar8 + 16.0 + fVar7,fVar9,0,0x3f800000,
                (float)*(ushort *)(param_1 + 0x10),0);
  FUN_14019a410(lVar4,0x112,fVar12 + fVar7,fVar9 + -2.0,0,0x3f800000,
                (float)*(ushort *)(param_1 + 0x10),0);
  FUN_14019a410(lVar4,0x112,fVar12 + 8.0 + fVar7,fVar9 + -2.0,0,0x3f800000,
                (float)*(ushort *)(param_1 + 0x10),0);
  DAT_14040a878 = DAT_14040a878 + 7.0;
  return;
}
