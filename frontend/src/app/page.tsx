import { Card } from '@/components/ui/Card';
import { Icon } from '@/components/ui/Icon';
import { formatVietnameseDate } from '@/lib/format';

export default function HomePage() {
  return <div className="space-y-8">
    <header><p className="text-sm font-medium text-primary">{formatVietnameseDate(new Date())}</p><h1 className="mt-2 font-display text-4xl font-semibold sm:text-5xl">Chào bạn, Minh</h1><p className="mt-3 max-w-xl text-on-surface-variant">Mỗi ngày một nhịp nhỏ. Hãy bắt đầu từ điều quan trọng nhất với bạn hôm nay.</p></header>
    <div className="grid gap-5 md:grid-cols-3"><Card><Icon name="calendar_month" className="text-2xl text-primary" /><h2 className="mt-4 font-display text-xl">Ngày của bạn</h2><p className="mt-2 text-sm text-on-surface-variant">Lịch trình và những việc cần ưu tiên sẽ xuất hiện ở đây.</p></Card><Card><Icon name="check_circle" className="text-2xl text-primary" /><h2 className="mt-4 font-display text-xl">Thói quen nhỏ</h2><p className="mt-2 text-sm text-on-surface-variant">Theo dõi những điều bạn muốn duy trì mỗi ngày.</p></Card><Card><Icon name="timer" className="text-2xl text-secondary" /><h2 className="mt-4 font-display text-xl">Khoảng tập trung</h2><p className="mt-2 text-sm text-on-surface-variant font-mono tabular-nums">25:00</p></Card></div>
  </div>;
}
