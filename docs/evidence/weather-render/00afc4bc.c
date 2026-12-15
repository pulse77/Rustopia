
/* WARNING: Removing unreachable block (ram,0x00afc6e0) */
/* NightStar::Init(int) */

void __thiscall NightStar::Init(NightStar *this,int param_1)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  undefined4 uVar6;
  float fVar7;
  float local_74;
  float local_70;
  
  GetScreenSize();
  GetScreenSize();
  uVar6 = RandomRangeFloat(-8.0,local_70 + 8.0);
  *(undefined4 *)(this + 4) = uVar6;
  uVar6 = RandomRangeFloat(-8.0,local_74 + 8.0);
  *(undefined4 *)(this + 8) = uVar6;
  uVar6 = RandomRangeFloat(0.0,360.0);
  *(undefined4 *)(this + 0xc) = uVar6;
  fVar7 = (float)RandomRangeFloat(0.2,2.0);
  *(float *)(this + 0x10) = local_70 * 0.0009765625 * fVar7;
  RandomRange(200,0x100);
  iVar5 = 0xff;
  if ((int)(*(float *)(this + 0x10) * 255.0) < 0x100) {
    iVar5 = (int)(*(float *)(this + 0x10) * 255.0);
  }
  if (param_1 == 0x1e) {
LAB_00afc5b0:
    uVar6 = RandomRange(0,4);
    switch(uVar6) {
    case 0:
      iVar5 = iVar5 + -0x3800;
      break;
    case 1:
      iVar5 = iVar5 + -0x37003800;
      break;
    case 2:
      iVar5 = iVar5 + -0x373800;
      break;
    case 3:
      iVar5 = iVar5 + -0x37000100;
      break;
    case 4:
      iVar5 = iVar5 + -0x100;
      break;
    default:
      goto switchD_00afc5d8_default;
    }
  }
  else if (param_1 == 0x16) {
    iVar5 = -0x37ff01;
  }
  else {
    if (param_1 == 2) goto LAB_00afc5b0;
    iVar1 = RandomRange(0,0x80);
    if (param_1 == 0x10) {
      iVar2 = RandomRange(200,0xff);
      iVar4 = 0x80;
      iVar3 = 0;
    }
    else {
      iVar2 = RandomRange(0x80,0xff);
      iVar3 = 200;
      iVar4 = 0xff;
    }
    iVar3 = RandomRange(iVar3,iVar4);
    if (iVar5 < 0) {
      iVar5 = iVar5 + 1;
    }
    iVar5 = iVar1 * 0x100 + (iVar5 >> 1) + iVar2 * 0x10000 + iVar3 * 0x1000000;
  }
  *(int *)(this + 0x18) = iVar5;
switchD_00afc5d8_default:
  uVar6 = RandomRange(0,7);
  *(undefined4 *)this = uVar6;
  uVar6 = RandomRangeFloat(-30.0,30.0);
  *(undefined4 *)(this + 0x14) = uVar6;
  return;
}

