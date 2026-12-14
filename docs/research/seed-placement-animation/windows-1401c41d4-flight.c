void FUN_1401c41d4(int *param_1)

{
  float fVar1;
  float fVar2;
  float fVar3;
  int iVar4;
  int iVar5;
  longlong lVar6;
  longlong lVar7;
  undefined8 uVar8;
  float *pfVar9;
  float fVar10;
  float fVar11;
  undefined1 local_res8 [8];
  float local_48;
  float local_44;

  iVar4 = *param_1;
  lVar6 = FUN_1400a20d8();
  fVar1 = (float)param_1[3];
  fVar2 = (float)param_1[4];
  lVar6 = *(longlong *)(lVar6 + 8);
  if (param_1[10] == 0) {
    DAT_14040b420 = DAT_14040b420 + 1;
    iVar5 = FUN_1402d3d58();
    if (iVar5 % 100 == 0x17) {
      DAT_14040b424 = DAT_14040b424 + (float)(int)DAT_14040b41c;
    }
    pfVar9 = &local_48;
    fVar11 = (float)param_1[9];
    iVar5 = (int)(longlong)((float)param_1[0xd] * 255.0);
    local_48 = fVar1 + -16.0;
    local_44 = fVar2 + -16.0;
  }
  else {
    DAT_14040b420 = DAT_14040b420 + 0x54;
    fVar10 = (1.0 - (float)param_1[9]) * 0.5 * 32.0;
    lVar7 = FUN_1401b4b80();
    fVar3 = (float)param_1[0xd];
    fVar11 = *(float *)(lVar7 + 0x20) * (float)param_1[9];
    local_48 = fVar1 + -16.0 + fVar10;
    local_44 = fVar2 + -16.0 + fVar10;
    uVar8 = FUN_1401b4b80();
    pfVar9 = (float *)FUN_1402a6e80(uVar8,local_res8,&local_48);
    iVar5 = (int)(longlong)(fVar3 * 255.0);
  }
  FUN_140234710((longlong)iVar4 * 0x378 + lVar6,pfVar9,fVar11,iVar5 + -0x100,0xffffffff,param_1[8],2
                ,0);
  return;
}
