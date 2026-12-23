import { onBeforeUnmount, onMounted, type Ref } from 'vue';
import type { StudentOrder } from '@/repository/store/dto';

const RETRY_MS = 5000;

/** Status pembayaran didorong server lewat SSE. Koneksi ditutup server begitu statusnya final. */
export function useOrderStream(order: Ref<StudentOrder>) {
    let source: EventSource | null = null;
    let retry = 0;

    function open() {
        source = new EventSource(`/api/orders/${order.value.id}/stream`);
        source.addEventListener('update', (event: MessageEvent<string>) => {
            if (event.data === '</stream>') {
                source?.close();
            } else {
                order.value = JSON.parse(event.data) as StudentOrder;
            }
        });
        // Koneksi putus disambung ulang oleh browser, tapi respons error (mis. 503) tidak.
        source.onerror = () => {
            if (source?.readyState === EventSource.CLOSED) {
                retry = window.setTimeout(open, RETRY_MS);
            }
        };
    }

    onMounted(() => {
        if (order.value.status === 'pending' || order.value.access_status === 'processing') {
            open();
        }
    });
    onBeforeUnmount(() => {
        window.clearTimeout(retry);
        source?.close();
    });
}
